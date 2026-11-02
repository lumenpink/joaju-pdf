//! C-ABI Foreign Function Interface (FFI) for `joaju-pdf`.

use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use std::ptr;

const C_VERSION_BYTES: &[u8] = concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes();

/// Returns the library SemVer string as a null-terminated static C string.
#[no_mangle]
pub extern "C" fn joaju_pdf_version() -> *const c_char {
    C_VERSION_BYTES.as_ptr() as *const c_char
}

/// Virtual binary or source asset passed across C-ABI.
#[repr(C)]
pub struct JoajuPdfAsset {
    pub name: *const c_char,
    pub data: *const u8,
    pub len: usize,
}

/// Compiles Typst source text with optional virtual assets to PDF bytes via C-ABI.
///
/// # Safety
/// The caller must free non-null `out_pdf_data` via [`joaju_pdf_free_bytes`] and
/// non-null `out_error` via [`joaju_pdf_free_string`].
#[no_mangle]
pub unsafe extern "C" fn joaju_pdf_compile_with_assets(
    typst_code: *const c_char,
    assets_ptr: *const JoajuPdfAsset,
    assets_len: usize,
    out_pdf_data: *mut *mut u8,
    out_pdf_len: *mut usize,
    out_error: *mut *mut c_char,
) -> i32 {
    if !out_pdf_data.is_null() {
        *out_pdf_data = ptr::null_mut();
    }
    if !out_pdf_len.is_null() {
        *out_pdf_len = 0;
    }
    if !out_error.is_null() {
        *out_error = ptr::null_mut();
    }

    if typst_code.is_null() {
        if !out_error.is_null() {
            if let Ok(c_err) = CString::new("typst_code pointer is null") {
                *out_error = c_err.into_raw();
            }
        }
        return -1;
    }

    let code_str = match CStr::from_ptr(typst_code).to_str() {
        Ok(s) => s,
        Err(e) => {
            if !out_error.is_null() {
                if let Ok(c_err) = CString::new(format!("UTF-8 error in typst_code: {}", e)) {
                    *out_error = c_err.into_raw();
                }
            }
            return -1;
        }
    };

    let mut parsed_assets = Vec::with_capacity(assets_len);
    if !assets_ptr.is_null() && assets_len > 0 {
        let raw_slice = std::slice::from_raw_parts(assets_ptr, assets_len);
        for item in raw_slice {
            if !item.name.is_null() && !item.data.is_null() {
                if let Ok(name_str) = CStr::from_ptr(item.name).to_str() {
                    let bytes = std::slice::from_raw_parts(item.data, item.len);
                    parsed_assets.push((name_str, bytes));
                }
            }
        }
    }

    match crate::compile_typst_to_pdf_with_assets(code_str, parsed_assets) {
        Ok(pdf_bytes) => {
            if !out_pdf_len.is_null() {
                *out_pdf_len = pdf_bytes.len();
            }
            if !out_pdf_data.is_null() {
                let mut boxed = pdf_bytes.into_boxed_slice();
                *out_pdf_data = boxed.as_mut_ptr();
                std::mem::forget(boxed);
            }
            0
        }
        Err(err) => {
            if !out_error.is_null() {
                if let Ok(c_err) = CString::new(err) {
                    *out_error = c_err.into_raw();
                }
            }
            -1
        }
    }
}

/// Compiles standalone Typst source text to PDF bytes via C-ABI.
///
/// # Safety
/// See [`joaju_pdf_compile_with_assets`].
#[no_mangle]
pub unsafe extern "C" fn joaju_pdf_compile_typst_to_pdf(
    typst_code: *const c_char,
    out_pdf_data: *mut *mut u8,
    out_pdf_len: *mut usize,
    out_error: *mut *mut c_char,
) -> i32 {
    joaju_pdf_compile_with_assets(
        typst_code,
        ptr::null(),
        0,
        out_pdf_data,
        out_pdf_len,
        out_error,
    )
}

/// Compatibility alias matching `joaju_compile_typst_to_pdf`.
///
/// # Safety
/// See [`joaju_pdf_compile_typst_to_pdf`].
#[no_mangle]
pub unsafe extern "C" fn joaju_compile_typst_to_pdf(
    typst_code: *const c_char,
    out_pdf_data: *mut *mut u8,
    out_pdf_len: *mut usize,
    out_error: *mut *mut c_char,
) -> i32 {
    joaju_pdf_compile_typst_to_pdf(typst_code, out_pdf_data, out_pdf_len, out_error)
}

/// Frees a byte slice allocated by the C-ABI FFI.
///
/// # Safety
/// `ptr` must point to a buffer allocated via `Box::into_raw` with length `len`.
#[no_mangle]
pub unsafe extern "C" fn joaju_pdf_free_bytes(ptr: *mut u8, len: usize) {
    if !ptr.is_null() && len > 0 {
        let slice = std::slice::from_raw_parts_mut(ptr, len);
        drop(Box::from_raw(slice));
    }
}

/// Compatibility alias matching `joaju_free_bytes`.
///
/// # Safety
/// See [`joaju_pdf_free_bytes`].
#[no_mangle]
pub unsafe extern "C" fn joaju_free_bytes(ptr: *mut u8, len: usize) {
    joaju_pdf_free_bytes(ptr, len);
}

/// Frees a string allocated by the C-ABI FFI.
///
/// # Safety
/// `ptr` must point to a string allocated via `CString::into_raw` or be null.
#[no_mangle]
pub unsafe extern "C" fn joaju_pdf_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop(CString::from_raw(ptr));
    }
}

/// Compatibility alias matching `joaju_free_string`.
///
/// # Safety
/// See [`joaju_pdf_free_string`].
#[no_mangle]
pub unsafe extern "C" fn joaju_free_string(ptr: *mut c_char) {
    joaju_pdf_free_string(ptr);
}
