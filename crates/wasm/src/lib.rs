#![allow(clippy::missing_safety_doc)]

use std::alloc::{Layout, alloc, dealloc};
use std::slice;
use std::sync::atomic::{AtomicUsize, Ordering};

use linkedin_animado_core::{TargetMode, inspect_bytes, json::report_to_json};

static LAST_LEN: AtomicUsize = AtomicUsize::new(0);

#[unsafe(no_mangle)]
pub extern "C" fn wasm_alloc(len: usize) -> *mut u8 {
    if len == 0 {
        return std::ptr::null_mut();
    }
    let Ok(layout) = Layout::from_size_align(len, 1) else {
        return std::ptr::null_mut();
    };
    unsafe { alloc(layout) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn wasm_dealloc(ptr: *mut u8, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    if let Ok(layout) = Layout::from_size_align(len, 1) {
        unsafe { dealloc(ptr, layout) };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn wasm_last_len() -> usize {
    LAST_LEN.load(Ordering::Relaxed)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn wasm_inspect_image(ptr: *const u8, len: usize, mode_code: u32) -> *mut u8 {
    let bytes = if ptr.is_null() || len == 0 {
        &[][..]
    } else {
        unsafe { slice::from_raw_parts(ptr, len) }
    };
    let report = inspect_bytes(bytes, TargetMode::from_code(mode_code));
    let json = report_to_json(&report).into_bytes();
    let out_len = json.len();
    let out_ptr = wasm_alloc(out_len);
    if out_ptr.is_null() {
        LAST_LEN.store(0, Ordering::Relaxed);
        return std::ptr::null_mut();
    }
    unsafe {
        std::ptr::copy_nonoverlapping(json.as_ptr(), out_ptr, out_len);
    }
    LAST_LEN.store(out_len, Ordering::Relaxed);
    out_ptr
}
