mod config;
mod log;
#[cfg(target_os = "linux")]
mod original;
mod sockaddr;

use config::get_config;
use libc::{c_int, socklen_t};
use sockaddr::{normalize_ip, parse_sockaddr, ParsedAddr};
use std::net::IpAddr;
use std::panic::AssertUnwindSafe;

/// errno を設定します。
/// Linux と macOS でスレッドローカル errno へのアクセス方法が異なります。
#[cfg(target_os = "linux")]
unsafe fn set_errno(e: c_int) {
    *libc::__errno_location() = e;
}

#[cfg(target_os = "macos")]
unsafe fn set_errno(e: c_int) {
    *libc::__error() = e;
}

/// 元の connect(2) を呼び出します。
/// Linux では dlsym(RTLD_NEXT) で取得した関数ポインタを使用します。
/// macOS では libc::connect を直接呼び出します（dyld interpose により元の実装に解決されます）。
#[cfg(target_os = "linux")]
unsafe fn call_original_connect(
    sockfd: c_int,
    addr: *const libc::sockaddr,
    addrlen: socklen_t,
) -> c_int {
    let original = original::get_original_connect();
    original(sockfd, addr, addrlen)
}

#[cfg(target_os = "macos")]
unsafe fn call_original_connect(
    sockfd: c_int,
    addr: *const libc::sockaddr,
    addrlen: socklen_t,
) -> c_int {
    libc::connect(sockfd, addr, addrlen)
}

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
    // sockaddr を解析します
    let parsed = match parse_sockaddr(addr, addrlen) {
        Some(p) => p,
        None => return call_original_connect(sockfd, addr, addrlen),
    };

    // AF_INET/AF_INET6 以外はパススルーします
    let (ip, port) = match parsed {
        ParsedAddr::V4 { ip, port } => (IpAddr::V4(ip), port),
        ParsedAddr::V6 { ip, port } => (IpAddr::V6(ip), port),
        ParsedAddr::Other => {
            log::log_passthrough_non_ip(sockfd);
            return call_original_connect(sockfd, addr, addrlen);
        }
    };

    // TCP 以外はパススルーします（UDP の connect 等）
    if !is_tcp_socket(sockfd) {
        log::log_passthrough_non_tcp(sockfd);
        return call_original_connect(sockfd, addr, addrlen);
    }

    // IPv4-mapped IPv6 を正規化します
    let ip = normalize_ip(ip);

    // 設定と照合します
    match get_config() {
        Some(cfg) if cfg.is_allowed(ip, port) => {
            log::log_allow(sockfd, ip, port);
            call_original_connect(sockfd, addr, addrlen)
        }
        _ => {
            log::log_deny(sockfd, ip, port);
            set_errno(libc::EACCES);
            -1
        }
    }
}

/// connect(2) フック関数の本体です。
/// panic を catch_unwind でラップし、フェイルクローズで処理します。
///
/// # Safety
///
/// libc の connect(2) と同じ呼び出し規約に従います。
unsafe fn connect_hook(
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
            set_errno(libc::EACCES);
            -1
        }
    }
}

// --- Linux: LD_PRELOAD によるシンボル上書き ---

/// Linux では #[no_mangle] で connect シンボルをエクスポートし、
/// LD_PRELOAD で libc の connect を上書きします。
#[cfg(target_os = "linux")]
#[no_mangle]
pub unsafe extern "C" fn connect(
    sockfd: c_int,
    addr: *const libc::sockaddr,
    addrlen: socklen_t,
) -> c_int {
    connect_hook(sockfd, addr, addrlen)
}

// --- macOS: DYLD_INSERT_LIBRARIES + __DATA,__interpose ---

/// macOS では dyld の interpose 機構を使用します。
/// connect_guard_interposed_connect を __DATA,__interpose セクションに登録し、
/// dyld が connect(2) の呼び出しをこの関数に置き換えます。
#[cfg(target_os = "macos")]
#[no_mangle]
pub unsafe extern "C" fn connect_guard_interposed_connect(
    sockfd: c_int,
    addr: *const libc::sockaddr,
    addrlen: socklen_t,
) -> c_int {
    connect_hook(sockfd, addr, addrlen)
}

// macOS の __DATA,__interpose セクションに interpose テーブルを登録します。
// dyld はこのテーブルを参照し、connect の呼び出しを
// connect_guard_interposed_connect に置き換えます。
#[cfg(target_os = "macos")]
mod interpose {
    /// Sync でない *const () を static に配置するためのラッパーです。
    /// interpose テーブルはプロセスロード時に dyld が読み取るだけなので安全です。
    #[repr(C)]
    pub struct InterposePair(pub *const (), pub *const ());
    unsafe impl Sync for InterposePair {}
}

#[cfg(target_os = "macos")]
#[used]
#[link_section = "__DATA,__interpose"]
static INTERPOSE_CONNECT: interpose::InterposePair = interpose::InterposePair(
    connect_guard_interposed_connect as *const (),
    libc::connect as *const (),
);
