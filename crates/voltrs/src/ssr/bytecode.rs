//! The server bundle as QuickJS bytecode. The first worker compiles it; the others, and workers started later
//! by the elastic pool, load the bytecode in about a millisecond instead of parsing the source again. The
//! bytecode leaves out the source text, which QuickJS would otherwise keep in every heap for
//! `Function.prototype.toString`: on the default template that is 1.9 MB less per worker.

use std::ffi::CString;
use std::sync::{Arc, Mutex};

use rquickjs::{Ctx, qjs};

/// Bytecode of the current bundle, shared by the workers of one pool.
#[derive(Default)]
pub(super) struct BytecodeCache {
    entry: Mutex<Option<(u64, Arc<[u8]>)>>,
}

impl BytecodeCache {
    /// The bytecode of bundle `generation`, compiling `code` in `ctx` when no worker has done so yet.
    pub(super) fn get_or_compile<'js>(
        &self,
        ctx: &Ctx<'js>,
        generation: u64,
        code: impl FnOnce() -> Result<String, String>,
        filename: &str,
    ) -> Result<Arc<[u8]>, CompileError> {
        if let Some((cached, bytes)) = self.entry.lock().ok().and_then(|entry| entry.clone())
            && cached == generation
        {
            return Ok(bytes);
        }
        let source = code().map_err(CompileError::Read)?;
        let bytes: Arc<[u8]> = compile(ctx, &source, filename).map_err(CompileError::Js)?.into();
        if let Ok(mut entry) = self.entry.lock() {
            *entry = Some((generation, bytes.clone()));
        }
        Ok(bytes)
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
