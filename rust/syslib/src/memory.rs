//! Memory allocation for applications (was `kmalloc.c`), from the kernel's own
//! heap.

use core::ffi::c_void;
use trs_types::SZ;

extern "C" {
    fn knl_Imalloc(size: SZ) -> *mut c_void;
    fn knl_Icalloc(nmemb: SZ, size: SZ) -> *mut c_void;
    fn knl_Irealloc(memory: *mut c_void, size: SZ) -> *mut c_void;
    fn knl_Ifree(memory: *mut c_void);
}

#[no_mangle]
unsafe extern "C" fn Kmalloc(size: SZ) -> *mut c_void {
    knl_Imalloc(size)
}

#[no_mangle]
unsafe extern "C" fn Kcalloc(nmemb: SZ, size: SZ) -> *mut c_void {
    knl_Icalloc(nmemb, size)
}

#[no_mangle]
unsafe extern "C" fn Krealloc(memory: *mut c_void, size: SZ) -> *mut c_void {
    knl_Irealloc(memory, size)
}

#[no_mangle]
unsafe extern "C" fn Kfree(memory: *mut c_void) {
    knl_Ifree(memory)
}
