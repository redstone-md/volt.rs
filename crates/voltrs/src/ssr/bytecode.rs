//! The server bundle as QuickJS bytecode. The first worker compiles it; the others, and workers started later
//! by the elastic pool, load the bytecode in about a millisecond instead of parsing the source again. The
//! bundle's bytecode keeps the source text of its functions, because libraries such as next-themes build inline
//! scripts from `Function.prototype.toString` during SSR. QuickJS stores a copy of that text for every function,
//! about 2.5 MB per worker; `[server] function_source = false` leaves it out. The scripts
//! built into the server (polyfills, `Intl`), which nothing stringifies, are always written without it.
//!
//! The bytecode is also written next to the bundle (`server-<hash>.qbc`), so `volt build`, which runs the
//! bundle to prerender pages, leaves it ready for the server: the first worker then skips parsing too.

use std::ffi::{CStr, CString};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use rquickjs::{Ctx, qjs};

/// Bytecode of the current bundle, shared by the workers of one pool.
#[derive(Default)]
pub(super) struct BytecodeCache {
    entry: Mutex<Option<(u64, Arc<[u8]>)>>,
    text: Source,
}

impl BytecodeCache {
    /// A cache whose bundle bytecode keeps function source when `function_source` is set.
    pub(super) fn new(function_source: bool) -> Self {
        let text = if function_source { Source::Keep } else { Source::Strip };
        Self { entry: Mutex::default(), text }
    }

    /// The bytecode of bundle `generation`: shared by an earlier worker, read from the file written next to the
    /// bundle when it matches this build of QuickJS and the bundle source, else compiled in `ctx` and written.
    pub(super) fn get_or_compile<'js>(
        &self,
        ctx: &Ctx<'js>,
        generation: u64,
        bundle: &Path,
    ) -> Result<Arc<[u8]>, CompileError> {
        if let Some((cached, bytes)) = self.entry.lock().ok().and_then(|entry| entry.clone())
            && cached == generation
        {
            return Ok(bytes);
        }
        let source = std::fs::read_to_string(bundle)
            .map_err(|e| CompileError::Read(format!("cannot read server bundle {}: {e}", bundle.display())))?;
        let key = fingerprint(&source, self.text);
        // A damaged file that still carries the right header is recompiled rather than failing every worker.
        let stored = read_file(&file_of(bundle), key).filter(|bytes| readable(ctx, bytes));
        let bytes: Arc<[u8]> = match stored {
            Some(bytes) => bytes.into(),
            None => {
                let bytes =
                    compile(ctx, &source, &bundle.display().to_string(), self.text).map_err(CompileError::Js)?;
                write_file(&file_of(bundle), key, &bytes);
                bytes.into()
            }
        };
        if let Ok(mut entry) = self.entry.lock() {
            *entry = Some((generation, bytes.clone()));
        }
        Ok(bytes)
    }
}

const MAGIC: &[u8; 4] = b"VQBC";

fn file_of(bundle: &Path) -> PathBuf {
    bundle.with_extension("qbc")
}

/// FNV-1a over the voltrs and QuickJS versions, whether function source is kept and the bundle source: bytecode is
/// only valid for the same QuickJS build, and a stable hash lets the CLI and the server agree when they link the
/// same versions. Files of 0.0.5, which always stripped the source, never match: their key had no mode.
fn fingerprint(source: &str, text: Source) -> u64 {
    // SAFETY: `JS_GetVersion` returns a static NUL-terminated string.
    let quickjs = unsafe { CStr::from_ptr(qjs::JS_GetVersion()) }.to_bytes();
    let mode: &[u8] = if text == Source::Keep { b"source" } else { b"stripped" };
    let parts: [&[u8]; 4] = [env!("CARGO_PKG_VERSION").as_bytes(), quickjs, mode, source.as_bytes()];
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in parts.iter().flat_map(|part| part.iter().chain(&[0])) {
        hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn read_file(path: &Path, key: u64) -> Option<Vec<u8>> {
    let mut bytes = std::fs::read(path).ok()?;
    let header = bytes.get(..12)?;
    if &header[..4] != MAGIC || header[4..12] != key.to_le_bytes() {
        return None;
    }
    bytes.drain(..12);
    Some(bytes)
}

/// Writes through a temporary file so a concurrent reader never sees half a file; a read-only directory
/// only costs the next start a compile. The temporary name is unique per write, so workers of one process
/// that compile at the same time never write into the same file.
fn write_file(path: &Path, key: u64, bytes: &[u8]) {
    static WRITES: AtomicU64 = AtomicU64::new(0);
    let write = WRITES.fetch_add(1, Ordering::Relaxed);
    let temporary = path.with_extension(format!("qbc.{}.{write}", std::process::id()));
    let mut content = Vec::with_capacity(bytes.len() + 12);
    content.extend_from_slice(MAGIC);
    content.extend_from_slice(&key.to_le_bytes());
    content.extend_from_slice(bytes);
    if std::fs::write(&temporary, content).is_err() || std::fs::rename(&temporary, path).is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
}

/// A built-in script's name and bytecode.
type Builtin = (&'static str, Arc<[u8]>);

/// Runs one of the scripts built into the server (polyfills, `Intl`) from bytecode compiled once per process.
pub(super) fn run_builtin<'js>(ctx: &Ctx<'js>, name: &'static str, source: &'static str) -> rquickjs::Result<()> {
    static COMPILED: Mutex<Vec<Builtin>> = Mutex::new(Vec::new());
    let cached = COMPILED.lock().ok().and_then(|c| c.iter().find(|(n, _)| *n == name).map(|(_, b)| b.clone()));
    let bytes = match cached {
        Some(bytes) => bytes,
        None => {
            let bytes: Arc<[u8]> = compile(ctx, source, name, Source::Strip)?.into();
            if let Ok(mut compiled) = COMPILED.lock() {
                compiled.push((name, bytes.clone()));
            }
            bytes
        }
    };
    run(ctx, &bytes)
}

/// Why the bundle could not be turned into bytecode.
pub(super) enum CompileError {
    Read(String),
    Js(rquickjs::Error),
}

/// Whether compiled bytecode keeps the source text that `Function.prototype.toString` returns.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Source {
    #[default]
    Keep,
    Strip,
}

/// Compiles `source` as a global (non-module, sloppy) script, as `eval` would run it, and serializes it, with or
/// without its source text. Debug information stays, so stack traces keep file names and line numbers.
fn compile<'js>(ctx: &Ctx<'js>, source: &str, filename: &str, text: Source) -> rquickjs::Result<Vec<u8>> {
    let source = CString::new(source).map_err(|_| rquickjs::Error::new_from_js("string", "script without NUL"))?;
    let filename = CString::new(filename).unwrap_or_default();
    let raw = ctx.as_raw().as_ptr();
    // SAFETY: `raw` is the live context of `ctx`; `source` is NUL-terminated as `JS_Eval` requires; the compiled
    // function and the buffer `JS_WriteObject` allocates are both freed before returning.
    unsafe {
        let function = qjs::JS_Eval(
            raw,
            source.as_ptr(),
            source.as_bytes().len() as _,
            filename.as_ptr(),
            (qjs::JS_EVAL_TYPE_GLOBAL | qjs::JS_EVAL_FLAG_COMPILE_ONLY) as i32,
        );
        if qjs::JS_IsException(function) {
            return Err(rquickjs::Error::Exception);
        }
        let mut size = 0;
        let mut flags = qjs::JS_WRITE_OBJ_BYTECODE;
        if text == Source::Strip {
            flags |= qjs::JS_WRITE_OBJ_STRIP_SOURCE;
        }
        let buffer = qjs::JS_WriteObject(raw, &mut size, function, flags as i32);
        qjs::JS_FreeValue(raw, function);
        if buffer.is_null() {
            return Err(rquickjs::Error::Exception);
        }
        let bytes = std::slice::from_raw_parts(buffer, size as usize).to_vec();
        qjs::js_free(raw, buffer.cast());
        Ok(bytes)
    }
}

/// Whether `bytes` deserialize as bytecode in `ctx`, without running them.
fn readable<'js>(ctx: &Ctx<'js>, bytes: &[u8]) -> bool {
    let raw = ctx.as_raw().as_ptr();
    // SAFETY: `raw` is the live context of `ctx`; the function read here is freed without being evaluated, and a
    // pending exception from a failed read is cleared so the compile that follows starts clean.
    unsafe {
        let function = qjs::JS_ReadObject(raw, bytes.as_ptr(), bytes.len() as _, qjs::JS_READ_OBJ_BYTECODE as i32);
        if qjs::JS_IsException(function) {
            qjs::JS_FreeValue(raw, qjs::JS_GetException(raw));
            return false;
        }
        qjs::JS_FreeValue(raw, function);
        true
    }
}

/// Evaluates bytecode written by [`compile`] in the global scope of `ctx`.
pub(super) fn run<'js>(ctx: &Ctx<'js>, bytes: &[u8]) -> rquickjs::Result<()> {
    let raw = ctx.as_raw().as_ptr();
    // SAFETY: `raw` is the live context of `ctx`; `JS_EvalFunction` takes ownership of the function it is given,
    // and the value it returns is freed here.
    unsafe {
        let function = qjs::JS_ReadObject(raw, bytes.as_ptr(), bytes.len() as _, qjs::JS_READ_OBJ_BYTECODE as i32);
        if qjs::JS_IsException(function) {
            return Err(rquickjs::Error::Exception);
        }
        let result = qjs::JS_EvalFunction(raw, function);
        let failed = qjs::JS_IsException(result);
        qjs::JS_FreeValue(raw, result);
        if failed { Err(rquickjs::Error::Exception) } else { Ok(()) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_back_only_bytecode_of_the_same_source() {
        let dir = std::env::temp_dir().join(format!("volt-qbc-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = file_of(&dir.join("server-1.js"));
        let key = fingerprint("let a = 1;", Source::Keep);
        write_file(&file, key, &[1, 2, 3]);
        assert_eq!(read_file(&file, key), Some(vec![1, 2, 3]));
        assert_eq!(read_file(&file, fingerprint("let a = 2;", Source::Keep)), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn recompiles_a_damaged_file_with_a_valid_header() {
        let dir = std::env::temp_dir().join(format!("volt-qbc-bad-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let bundle = dir.join("server-2.js");
        let source = "globalThis.answer = 42;";
        std::fs::write(&bundle, source).unwrap();
        write_file(&file_of(&bundle), fingerprint(source, Source::Keep), &[0xff; 16]);
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            let bytes = BytecodeCache::default().get_or_compile(&ctx, 1, &bundle).ok().unwrap();
            run(&ctx, &bytes).unwrap();
            assert_eq!(ctx.globals().get::<_, i32>("answer").unwrap(), 42);
        });
        assert!(
            read_file(&file_of(&bundle), fingerprint(source, Source::Keep)).is_some_and(|bytes| bytes != [0xff; 16])
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// next-themes and similar libraries inline `String(fn)` into the HTML: the bundle must keep function source.
    #[test]
    fn bundle_bytecode_keeps_function_source() {
        let dir = std::env::temp_dir().join(format!("volt-qbc-src-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let bundle = dir.join("server-3.js");
        const SOURCE: &str = "function theme(a) { return a + 1; }\nglobalThis.text = String(theme);";
        std::fs::write(&bundle, SOURCE).unwrap();
        let runtime = rquickjs::Runtime::new().unwrap();
        let context = rquickjs::Context::full(&runtime).unwrap();
        context.with(|ctx| {
            for generation in [1, 2] {
                let bytes = BytecodeCache::default().get_or_compile(&ctx, generation, &bundle).ok().unwrap();
                run(&ctx, &bytes).unwrap();
                let text: String = ctx.globals().get("text").unwrap();
                assert_eq!(text, "function theme(a) { return a + 1; }");
            }
            // Opting out recompiles instead of reusing the file written with source, and strips it.
            let bytes = BytecodeCache::new(false).get_or_compile(&ctx, 3, &bundle).ok().unwrap();
            run(&ctx, &bytes).unwrap();
            let text: String = ctx.globals().get("text").unwrap();
            assert!(text.contains("[native code]"), "{text}");
        });
        assert!(read_file(&file_of(&bundle), fingerprint(SOURCE, Source::Strip)).is_some());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
