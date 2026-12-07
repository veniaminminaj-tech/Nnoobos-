//! Minimal freestanding C memory routines required by compiler-generated code.

#![allow(unsafe_code)]

use core::ffi::c_void;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn memset(dst: *mut c_void, value: i32, count: usize) -> *mut c_void {
    let bytes = dst.cast::<u8>();
    for index in 0..count {
        unsafe { bytes.add(index).write(value as u8); }
    }
    dst
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn memcpy(
    dst: *mut c_void,
    src: *const c_void,
    count: usize,
) -> *mut c_void {
    let destination = dst.cast::<u8>();
    let source = src.cast::<u8>();
    for index in 0..count {
        let byte = unsafe { source.add(index).read() };
        unsafe { destination.add(index).write(byte); }
    }
    dst
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn memmove(
    dst: *mut c_void,
    src: *const c_void,
    count: usize,
) -> *mut c_void {
    let destination = dst.cast::<u8>();
    let source = src.cast::<u8>();
    if (destination as usize) <= (source as usize) {
        for index in 0..count {
            let byte = unsafe { source.add(index).read() };
            unsafe { destination.add(index).write(byte); }
        }
    } else {
        for index in (0..count).rev() {
            let byte = unsafe { source.add(index).read() };
            unsafe { destination.add(index).write(byte); }
        }
    }
    dst
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn memcmp(
    left: *const c_void,
    right: *const c_void,
    count: usize,
) -> i32 {
    let left = left.cast::<u8>();
    let right = right.cast::<u8>();
    for index in 0..count {
        let a = unsafe { left.add(index).read() };
        let b = unsafe { right.add(index).read() };
        if a != b {
            return a as i32 - b as i32;
        }
    }
    0
}
