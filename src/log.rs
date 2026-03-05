use std::net::IpAddr;
use std::sync::OnceLock;

/// ログレベルの定義です。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    None = 0,
    Error = 1,
    Info = 2,
    Debug = 3,
}

static LOG_LEVEL: OnceLock<Level> = OnceLock::new();

/// 環境変数 `CONNECT_GUARD_LOG` からログレベルを取得します。
/// デフォルトは `error` です。
fn get_log_level() -> &'static Level {
    LOG_LEVEL.get_or_init(|| match std::env::var("CONNECT_GUARD_LOG") {
        Ok(val) => match val.as_str() {
            "none" => Level::None,
            "error" => Level::Error,
            "info" => Level::Info,
            "debug" => Level::Debug,
            _ => Level::Error,
        },
        Err(_) => Level::Error,
    })
}

/// 指定レベルのログ出力が有効かどうかを判定します。
pub fn enabled(level: Level) -> bool {
    *get_log_level() >= level
}

/// スタック上の固定バッファに文字列を組み立てるための構造体です。
/// ヒープアロケーションを行わず、シグナルセーフです。
struct StackBuf {
    buf: [u8; 512],
    pos: usize,
}

impl StackBuf {
    fn new() -> Self {
        Self {
            buf: [0u8; 512],
            pos: 0,
        }
    }

    fn push_bytes(&mut self, bytes: &[u8]) {
        let remaining = self.buf.len() - self.pos;
        let len = bytes.len().min(remaining);
        self.buf[self.pos..self.pos + len].copy_from_slice(&bytes[..len]);
        self.pos += len;
    }

    fn push_str(&mut self, s: &str) {
        self.push_bytes(s.as_bytes());
    }

    fn push_u16(&mut self, mut n: u16) {
        if n == 0 {
            self.push_bytes(b"0");
            return;
        }
        let mut digits = [0u8; 5];
        let mut i = 0;
        while n > 0 {
            digits[i] = b'0' + (n % 10) as u8;
            n /= 10;
            i += 1;
        }
        while i > 0 {
            i -= 1;
            self.push_bytes(&[digits[i]]);
        }
    }

    fn push_i32(&mut self, n: i32) {
        if n == i32::MIN {
            self.push_str("-2147483648");
            return;
        }
        let mut n = if n < 0 {
            self.push_bytes(b"-");
            -n
        } else {
            n
        };
        if n == 0 {
            self.push_bytes(b"0");
            return;
        }
        let mut digits = [0u8; 10];
        let mut i = 0;
        while n > 0 {
            digits[i] = b'0' + (n % 10) as u8;
            n /= 10;
            i += 1;
        }
        while i > 0 {
            i -= 1;
            self.push_bytes(&[digits[i]]);
        }
    }

    fn push_usize(&mut self, mut n: usize) {
        if n == 0 {
            self.push_bytes(b"0");
            return;
        }
        let mut digits = [0u8; 20];
        let mut i = 0;
        while n > 0 {
            digits[i] = b'0' + (n % 10) as u8;
            n /= 10;
            i += 1;
        }
        while i > 0 {
            i -= 1;
            self.push_bytes(&[digits[i]]);
        }
    }

    fn push_ipv4(&mut self, octets: [u8; 4]) {
        for (idx, &octet) in octets.iter().enumerate() {
            if idx > 0 {
                self.push_bytes(b".");
            }
            self.push_u16(octet as u16);
        }
    }

    fn push_ipv6(&mut self, segments: [u16; 8]) {
        for (idx, &seg) in segments.iter().enumerate() {
            if idx > 0 {
                self.push_bytes(b":");
            }
            // 16進数で出力します
            let mut hex = [0u8; 4];
            let mut s = seg;
            for h in hex.iter_mut().rev() {
                let d = (s & 0xf) as u8;
                *h = if d < 10 { b'0' + d } else { b'a' + d - 10 };
                s >>= 4;
            }
            // 先頭のゼロを省略します
            let start = hex.iter().position(|&b| b != b'0').unwrap_or(3);
            self.push_bytes(&hex[start..]);
        }
    }

    fn push_ip(&mut self, ip: IpAddr) {
        match ip {
            IpAddr::V4(v4) => self.push_ipv4(v4.octets()),
            IpAddr::V6(v6) => self.push_ipv6(v6.segments()),
        }
    }

    fn as_bytes(&self) -> &[u8] {
        &self.buf[..self.pos]
    }
}

/// libc::write(2, ...) で stderr に書き込みます。シグナルセーフです。
fn write_stderr_raw(bytes: &[u8]) {
    unsafe {
        libc::write(2, bytes.as_ptr() as *const libc::c_void, bytes.len());
    }
}

/// ALLOW/DENY の判定結果をログ出力します（info レベル）。
pub fn log_allow(fd: i32, ip: IpAddr, port: u16) {
    if !enabled(Level::Info) {
        return;
    }
    let mut buf = StackBuf::new();
    buf.push_str("connect_guard: ALLOW fd=");
    buf.push_i32(fd);
    buf.push_str(" -> ");
    buf.push_ip(ip);
    buf.push_str(":");
    buf.push_u16(port);
    buf.push_str("\n");
    write_stderr_raw(buf.as_bytes());
}

/// 接続拒否をログ出力します（info レベル）。
pub fn log_deny(fd: i32, ip: IpAddr, port: u16) {
    if !enabled(Level::Info) {
        return;
    }
    let mut buf = StackBuf::new();
    buf.push_str("connect_guard: DENY fd=");
    buf.push_i32(fd);
    buf.push_str(" -> ");
    buf.push_ip(ip);
    buf.push_str(":");
    buf.push_u16(port);
    buf.push_str("\n");
    write_stderr_raw(buf.as_bytes());
}

/// エラーメッセージをログ出力します（error レベル）。
pub fn log_error(msg: &str) {
    if !enabled(Level::Error) {
        return;
    }
    let mut buf = StackBuf::new();
    buf.push_str("connect_guard: ");
    buf.push_str(msg);
    buf.push_str("\n");
    write_stderr_raw(buf.as_bytes());
}

/// エラーメッセージと追加情報をログ出力します（error レベル）。
pub fn log_error_with(msg: &str, detail: &str) {
    if !enabled(Level::Error) {
        return;
    }
    let mut buf = StackBuf::new();
    buf.push_str("connect_guard: ");
    buf.push_str(msg);
    buf.push_str(detail);
    buf.push_str("\n");
    write_stderr_raw(buf.as_bytes());
}

/// デバッグメッセージをログ出力します（debug レベル）。
#[allow(dead_code)]
pub fn log_debug(msg: &str) {
    if !enabled(Level::Debug) {
        return;
    }
    let mut buf = StackBuf::new();
    buf.push_str("connect_guard: ");
    buf.push_str(msg);
    buf.push_str("\n");
    write_stderr_raw(buf.as_bytes());
}

/// 設定ロード完了をログ出力します（debug レベル）。
pub fn log_rules_loaded(count: usize, path: &str) {
    if !enabled(Level::Debug) {
        return;
    }
    let mut buf = StackBuf::new();
    buf.push_str("connect_guard: loaded ");
    buf.push_usize(count);
    buf.push_str(" rules from ");
    buf.push_str(path);
    buf.push_str("\n");
    write_stderr_raw(buf.as_bytes());
}

/// パニック発生をログ出力します（error レベル）。
pub fn log_panic() {
    // パニック時は常に出力します（Level チェックしない）
    let mut buf = StackBuf::new();
    buf.push_str("connect_guard: panic caught, denying connection (EACCES)\n");
    write_stderr_raw(buf.as_bytes());
}

/// 非 TCP ソケットのパススルーをログ出力します（debug レベル）。
pub fn log_passthrough_non_tcp(fd: i32) {
    if !enabled(Level::Debug) {
        return;
    }
    let mut buf = StackBuf::new();
    buf.push_str("connect_guard: passthrough non-TCP fd=");
    buf.push_i32(fd);
    buf.push_str("\n");
    write_stderr_raw(buf.as_bytes());
}

/// 非 IP ソケットのパススルーをログ出力します（debug レベル）。
pub fn log_passthrough_non_ip(fd: i32) {
    if !enabled(Level::Debug) {
        return;
    }
    let mut buf = StackBuf::new();
    buf.push_str("connect_guard: passthrough non-IP fd=");
    buf.push_i32(fd);
    buf.push_str("\n");
    write_stderr_raw(buf.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stack_buf_push_u16() {
        let mut buf = StackBuf::new();
        buf.push_u16(0);
        assert_eq!(buf.as_bytes(), b"0");

        let mut buf = StackBuf::new();
        buf.push_u16(65535);
        assert_eq!(buf.as_bytes(), b"65535");

        let mut buf = StackBuf::new();
        buf.push_u16(443);
        assert_eq!(buf.as_bytes(), b"443");
    }

    #[test]
    fn test_stack_buf_push_i32() {
        let mut buf = StackBuf::new();
        buf.push_i32(0);
        assert_eq!(buf.as_bytes(), b"0");

        let mut buf = StackBuf::new();
        buf.push_i32(42);
        assert_eq!(buf.as_bytes(), b"42");

        let mut buf = StackBuf::new();
        buf.push_i32(-1);
        assert_eq!(buf.as_bytes(), b"-1");
    }

    #[test]
    fn test_stack_buf_push_ipv4() {
        let mut buf = StackBuf::new();
        buf.push_ipv4([10, 0, 0, 1]);
        assert_eq!(buf.as_bytes(), b"10.0.0.1");

        let mut buf = StackBuf::new();
        buf.push_ipv4([192, 168, 1, 100]);
        assert_eq!(buf.as_bytes(), b"192.168.1.100");
    }

    #[test]
    fn test_stack_buf_push_ipv6() {
        let mut buf = StackBuf::new();
        buf.push_ipv6([0xfd00, 0, 0, 0, 0, 0, 0, 1]);
        assert_eq!(buf.as_bytes(), b"fd00:0:0:0:0:0:0:1");
    }

    #[test]
    fn test_stack_buf_push_ip() {
        let mut buf = StackBuf::new();
        buf.push_ip("10.0.0.1".parse().unwrap());
        assert_eq!(buf.as_bytes(), b"10.0.0.1");

        let mut buf = StackBuf::new();
        buf.push_ip("fd00::1".parse().unwrap());
        assert_eq!(buf.as_bytes(), b"fd00:0:0:0:0:0:0:1");
    }

    #[test]
    fn test_stack_buf_overflow() {
        let mut buf = StackBuf::new();
        let long_str = "a".repeat(600);
        buf.push_str(&long_str);
        assert_eq!(buf.as_bytes().len(), 512);
    }

    #[test]
    fn test_push_i32_min() {
        let mut buf = StackBuf::new();
        buf.push_i32(i32::MIN);
        assert_eq!(buf.as_bytes(), b"-2147483648");
    }
}
