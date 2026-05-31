use core::{
    ptr,
    sync::atomic::{AtomicPtr, Ordering},
};

use alloc::{
    alloc::{Layout, alloc, dealloc},
    format,
};

use crate::{log_debug, log_error, log_info, log_warn};

// ---- VIRTUAL MEMORY SUPPORT ----
// const WASMTIME_PROT_READ: u32 = 1 << 0;
// const WASMTIME_PROT_WRITE: u32 = 1 << 1;
// const WASMTIME_PROT_EXEC: u32 = 1 << 2;

#[repr(C)]
pub struct WasmtimeMemoryImage {
    // Add fields as needed; opaque for Wasmtime
    _private: [u8; 0],
}

// ---- VIRTUAL MEMORY FUNCTIONS ----
#[unsafe(no_mangle)]
pub extern "C" fn wasmtime_mmap_new(
    size: usize,
    _prot_flags: u32, // Just give full permissions
    ret: *mut *mut u8,
) -> i32 {
    log_debug(&format!("wasmtime_mmap, size: 0x{size:x}"));
    unsafe {
        let layout = match Layout::from_size_align(size, 4096) {
            Ok(l) => l,
            Err(_) => {
                *ret = ptr::null_mut();
                return -1;
            }
        };
        let ptr = alloc(layout);
        if ptr.is_null() {
            log_warn(&format!("could not allocate 0x{size:x} bytes"));
            return -1;
        }
        *ret = ptr;
        log_info(&format!("allocated 0x{size:x} bytes at {ptr:p}"));
    }
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn wasmtime_mmap_remap(_addr: *mut u8, _size: usize, _prot_flags: u32) -> i32 {
    // Not supported on bare metal
    log_debug("wasmtime_mmap_remap");
    -1
}

#[unsafe(no_mangle)]
pub extern "C" fn wasmtime_munmap(ptr: *mut u8, size: usize) -> i32 {
    log_debug(&format!("wasmtime_mmap_munmap at {ptr:p}"));
    unsafe {
        let layout = match Layout::from_size_align(size, 4096) {
            Ok(l) => l,
            Err(_) => {
                log_error("failed to unmap");
                return -1;
            }
        };
        dealloc(ptr, layout);
    }
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn wasmtime_mprotect(_ptr: *mut u8, _size: usize, _prot_flags: u32) -> i32 {
    // Not supported on bare metal
    log_debug("wasmtime_mmap_mprotect");
    0
}

#[unsafe(no_mangle)]
pub extern "C" fn wasmtime_page_size() -> usize {
    4096
}

#[unsafe(no_mangle)]
pub extern "C" fn wasmtime_memory_image_new(
    _ptr: *const u8,
    _len: usize,
    ret: *mut *mut WasmtimeMemoryImage,
) -> i32 {
    log_debug("wasmtime_memory_image_new");
    unsafe {
        if !ret.is_null() {
            *ret = core::ptr::null_mut();
        }
    }
    0 // success, but no image
}

#[unsafe(no_mangle)]
pub extern "C" fn wasmtime_memory_image_map_at(
    _image: *mut WasmtimeMemoryImage,
    _addr: *mut u8,
    _len: usize,
) -> i32 {
    // Not supported on bare metal
    log_debug("wasmtime_memory_image_map_at");
    -1
}

#[unsafe(no_mangle)]
pub extern "C" fn wasmtime_memory_image_free(_image: *mut WasmtimeMemoryImage) {
    // Nothing to do for stub
    log_debug("wasmtime_memory_image_free");
}

// ---- TRAP HANDLING ----

// Source:     llvm-project/libc/include/llvm-libc-types/jmp_buf.h
// /* Program counter.  */
// long int __pc;
// /* Callee-saved registers.  */
// long int __regs[12];
// /* Stack pointer.  */
// long int __sp;
#[repr(C)]
#[derive(Debug)]
struct JmpBuf {
    pc: u64,
    regs: [u64; 12],
    sp: u64,
}

unsafe extern "C" {
    #[allow(dead_code)]
    pub fn setjmp(buf: *mut u8) -> i32;
    pub fn longjmp(buf: *const u8) -> i32;
}
#[unsafe(no_mangle)]
pub extern "C" fn wasmtime_setjmp(
    jmp_buf: *mut u8,
    callback: Option<extern "C" fn(*mut u8, *mut u8) -> bool>,
    payload: *mut u8,
    callee: *mut u8,
) -> bool {
    log_debug(&format!("setjmp on {jmp_buf:p}"));
    // if unsafe { setjmp(jmp_buf) } != 0 {
    //     print_debug("coming from a longjmp");
    //     return false;
    // }

    // print_debug("finished saving");
    // unsafe {
    //     print_debug(&format!("{:?}", *(jmp_buf as *mut JmpBuf)));
    // }

    if let Some(cb) = callback {
        log_debug(&format!("calling {cb:?}"));
        let res = cb(payload, callee);
        log_debug("done calling");
        res
    } else {
        false
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn wasmtime_longjmp(jmp_buf: *const u8) {
    log_debug(&format!("longjmp from {jmp_buf:p}"));
    unsafe {
        log_debug(&format!("{:?}", *(jmp_buf as *const JmpBuf)));
    }
    unsafe {
        longjmp(jmp_buf);
    }
}

pub type WasmtimeTrapHandlerT =
    extern "C" fn(ip: usize, fp: usize, has_faulting_addr: bool, faulting_addr: usize);

static G_HANDLER: AtomicPtr<()> = AtomicPtr::new(core::ptr::null_mut());

#[unsafe(no_mangle)]
pub extern "C" fn wasmtime_init_traps(handler: WasmtimeTrapHandlerT) -> i32 {
    log_debug("wasmtime_init_traps");
    G_HANDLER.store(handler as *mut (), Ordering::SeqCst);
    0
}

// ---- TLS SUPPORT ----
static mut WASMTIME_TLS: *mut u8 = ptr::null_mut();

#[unsafe(no_mangle)]
pub extern "C" fn wasmtime_tls_get() -> *mut u8 {
    log_debug("wasmtime_tls_get");
    unsafe { WASMTIME_TLS }
}

#[unsafe(no_mangle)]
pub extern "C" fn wasmtime_tls_set(ptr: *mut u8) {
    log_debug("wasmtime_tls_set");
    unsafe { WASMTIME_TLS = ptr }
}
