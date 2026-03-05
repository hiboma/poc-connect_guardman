use crate::log;
use libc::{c_int, sockaddr, socklen_t};
use std::sync::OnceLock;

pub type ConnectFn = unsafe extern "C" fn(c_int, *const sockaddr, socklen_t) -> c_int;

static ORIGINAL_CONNECT: OnceLock<ConnectFn> = OnceLock::new();

pub fn get_original_connect() -> ConnectFn {
    *ORIGINAL_CONNECT.get_or_init(|| unsafe {
        let ptr = libc::dlsym(libc::RTLD_NEXT, b"connect\0".as_ptr() as *const _);
        if ptr.is_null() {
            log::log_error("FATAL: dlsym(RTLD_NEXT, \"connect\") returned NULL");
            std::process::abort();
        }
        std::mem::transmute::<*mut libc::c_void, ConnectFn>(ptr)
    })
}
