mod config;
mod log;
mod original;
mod sockaddr;

use config::get_config;
use libc::{c_int, socklen_t};
use original::get_original_connect;
use sockaddr::{normalize_ip, parse_sockaddr, ParsedAddr};
use std::net::IpAddr;
use std::panic::AssertUnwindSafe;

/// ソケットが TCP (SOCK_STREAM) かどうかを判定します。
unsafe fn is_tcp_socket(sockfd: c_int) -> bool {
    let mut sock_type: libc::c_int = 0;
    let mut len: socklen_t = std::mem::size_of::<libc::c_int>() as socklen_t;
    let ret = libc::getsockopt(
        sockfd,
        libc::SOL_SOCKET,
        libc::SO_TYPE,
        &mut sock_type as *mut libc::c_int as *mut libc::c_void,
        &mut len,
    );
    ret == 0 && sock_type == libc::SOCK_STREAM
}

/// connect(2) の内部実装です。
unsafe fn connect_inner(
    sockfd: c_int,
    addr: *const libc::sockaddr,
    addrlen: socklen_t,
) -> c_int {
    let original = get_original_connect();

    // sockaddr を解析します
    let parsed = match parse_sockaddr(addr, addrlen) {
        Some(p) => p,
        None => return original(sockfd, addr, addrlen),
    };

    // AF_INET/AF_INET6 以外はパススルーします
    let (ip, port) = match parsed {
        ParsedAddr::V4 { ip, port } => (IpAddr::V4(ip), port),
        ParsedAddr::V6 { ip, port } => (IpAddr::V6(ip), port),
        ParsedAddr::Other => {
            log::log_passthrough_non_ip(sockfd);
            return original(sockfd, addr, addrlen);
        }
    };

    // TCP 以外はパススルーします（UDP の connect 等）
    if !is_tcp_socket(sockfd) {
        log::log_passthrough_non_tcp(sockfd);
        return original(sockfd, addr, addrlen);
    }

    // IPv4-mapped IPv6 を正規化します
    let ip = normalize_ip(ip);

    // 設定と照合します
    match get_config() {
        Some(cfg) if cfg.is_allowed(ip, port) => {
            log::log_allow(sockfd, ip, port);
            original(sockfd, addr, addrlen)
        }
        _ => {
            log::log_deny(sockfd, ip, port);
            *libc::__errno_location() = libc::EACCES;
            -1
        }
    }
}

/// connect(2) のフック関数です。
/// LD_PRELOAD で読み込まれると、libc の connect を上書きします。
///
/// # Safety
///
/// libc の connect(2) と同じ呼び出し規約に従います。
#[no_mangle]
pub unsafe extern "C" fn connect(
    sockfd: c_int,
    addr: *const libc::sockaddr,
    addrlen: socklen_t,
) -> c_int {
    let result = std::panic::catch_unwind(AssertUnwindSafe(|| {
        connect_inner(sockfd, addr, addrlen)
    }));

    match result {
        Ok(ret) => ret,
        Err(_) => {
            log::log_panic();
            *libc::__errno_location() = libc::EACCES;
            -1
        }
    }
}
