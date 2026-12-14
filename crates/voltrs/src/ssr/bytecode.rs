//! The server bundle as QuickJS bytecode. The first worker compiles it; the others, and workers started later
//! by the elastic pool, load the bytecode in about a millisecond instead of parsing the source again. The
//! bytecode leaves out the source text, which QuickJS would otherwise keep in every heap for
//! `Function.prototype.toString`: on the default template that is 1.9 MB less per worker.
//!
//! The bytecode is also written next to the bundle (`server-<hash>.qbc`), so `volt build`, which runs the
//! bundle to prerender pages, leaves it ready for the server: the first worker then skips parsing too.

use std::ffi::{CStr, CString};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use rquickjs::{Ctx, qjs};

/// Bytecode of the current bundle, shared by the workers of one pool.
#[derive(Default)]
pub(super) struct BytecodeCache {
    entry: Mutex<Option<(u64, Arc<[u8]>)>>,
}

impl BytecodeCache {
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
        let key = fingerprint(&source);
        let bytes: Arc<[u8]> = match read_file(&file_of(bundle), key) {
            Some(bytes) => bytes.into(),
            None => {
                let bytes = compile(ctx, &source, &bundle.display().to_string()).map_err(CompileError::Js)?;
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

/// FNV-1a over the voltrs and QuickJS versions and the bundle source: bytecode is only valid for the same
/// QuickJS build, and a stable hash lets the CLI and the server agree when they link the same versions.
fn fingerprint(source: &str) -> u64 {
    // SAFETY: `JS_GetVersion` returns a static NUL-terminated string.
    let quickjs = unsafe { CStr::from_ptr(qjs::JS_GetVersion()) }.to_bytes();
    let parts: [&[u8]; 3] = [env!("CARGO_PKG_VERSION").as_bytes(), quickjs, source.as_bytes()];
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
/// only costs the next start a compile.
fn write_file(path: &Path, key: u64, bytes: &[u8]) {
    let temporary = path.with_extension(format!("qbc.{}", std::process::id()));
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
            let bytes: Arc<[u8]> = compile(ctx, source, name)?.into();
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

/// Compiles `source` as a global (non-module, sloppy) script, as `eval` would run it, and serializes it
/// without its source text. Debug information stays, so stack traces keep file names and line numbers.
fn compile<'js>(ctx: &Ctx<'js>, source: &str, filename: &str) -> rquickjs::Result<Vec<u8>> {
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
        let flags = qjs::JS_WRITE_OBJ_BYTECODE | qjs::JS_WRITE_OBJ_STRIP_SOURCE;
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
        let key = fingerprint("let a = 1;");
        write_file(&file, key, &[1, 2, 3]);
        assert_eq!(read_file(&file, key), Some(vec![1, 2, 3]));
        assert_eq!(read_file(&file, fingerprint("let a = 2;")), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
