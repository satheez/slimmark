//! The C interface the Mac (Swift) and Windows (C#) apps call. Every call takes and returns JSON,
//! so the interface stays tiny and the same on both systems. Free every returned string with
//! slimmark_free. Calls are safe from many threads at once.

use std::ffi::{c_char, CStr, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};

use serde_json::{json, Value};

use crate::error::Error;

fn out(v: Value) -> *mut c_char {
    CString::new(v.to_string())
        .unwrap_or_else(|_| CString::new("{\"ok\":false}").unwrap())
        .into_raw()
}

fn err(e: &Error) -> Value {
    json!({ "ok": false, "error": e.code, "detail": e.detail })
}

fn input(p: *const c_char) -> Result<String, Error> {
    if p.is_null() {
        return Err(Error::request("null"));
    }
    unsafe { CStr::from_ptr(p) }
        .to_str()
        .map(str::to_owned)
        .map_err(|_| Error::request("not UTF-8"))
}

fn guarded(f: impl FnOnce() -> Result<Value, Error>) -> *mut c_char {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(v)) => out(v),
        Ok(Err(e)) => out(err(&e)),
        Err(_) => out(err(&Error::new("internal", "the engine stopped unexpectedly"))),
    }
}

/// {"version":"0.1.0","engine":{...}}
#[no_mangle]
pub extern "C" fn slimmark_version() -> *mut c_char {
    out(crate::about())
}

/// Request: see pipeline::Request. Response: pipeline::Response, or {"ok":false,"error":...}.
#[no_mangle]
pub extern "C" fn slimmark_compress(request_json: *const c_char) -> *mut c_char {
    guarded(|| {
        let text = input(request_json)?;
        let req: crate::Request = serde_json::from_str(&text).map_err(|e| Error::request(e.to_string()))?;
        let res = crate::compress(&req)?;
        serde_json::to_value(res).map_err(|e| Error::request(e.to_string()))
    })
}

/// Path in, {"ok":true,"format":"png","width":..,"height":..,"bytes":..,"needsSystemDecoder":false} out.
#[no_mangle]
pub extern "C" fn slimmark_probe(path: *const c_char) -> *mut c_char {
    guarded(|| {
        let path = input(path)?;
        crate::probe_file(&path)
    })
}

/// Request: {"output": "...zip", "entries": [{"path": "...", "name": "folder/photo.jpg"}]}.
#[no_mangle]
pub extern "C" fn slimmark_zip(request_json: *const c_char) -> *mut c_char {
    guarded(|| {
        let text = input(request_json)?;
        let req: crate::archive::ZipRequest = serde_json::from_str(&text).map_err(|e| Error::request(e.to_string()))?;
        let bytes = crate::archive::write_zip(&req)?;
        Ok(json!({ "ok": true, "bytes": bytes }))
    })
}

/// Frees a string returned by any slimmark_ call.
///
/// # Safety
/// `s` must be null or a string returned by a slimmark_ call, freed only once.
#[no_mangle]
pub unsafe extern "C" fn slimmark_free(s: *mut c_char) {
    if !s.is_null() {
        unsafe { drop(CString::from_raw(s)) };
    }
}
