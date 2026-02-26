use libc::{sockaddr, sockaddr_in, sockaddr_in6, socklen_t, AF_INET, AF_INET6};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

pub enum ParsedAddr {
    V4 { ip: Ipv4Addr, port: u16 },
    V6 { ip: Ipv6Addr, port: u16 },
    Other,
}

/// sockaddr を解析して IP アドレスとポートを抽出します。
///
/// # Safety
///
/// `addr` は有効な sockaddr 構造体を指し、`addrlen` はそのサイズ以上である必要があります。
pub unsafe fn parse_sockaddr(addr: *const sockaddr, addrlen: socklen_t) -> Option<ParsedAddr> {
    if addr.is_null() {
        return None;
    }

    let family = (*addr).sa_family as i32;

    match family {
        AF_INET => {
            if (addrlen as usize) < std::mem::size_of::<sockaddr_in>() {
                return None;
            }
            let addr_in = &*(addr as *const sockaddr_in);
            let ip = Ipv4Addr::from(u32::from_be(addr_in.sin_addr.s_addr));
            let port = u16::from_be(addr_in.sin_port);
            Some(ParsedAddr::V4 { ip, port })
        }
        AF_INET6 => {
            if (addrlen as usize) < std::mem::size_of::<sockaddr_in6>() {
                return None;
            }
            let addr_in6 = &*(addr as *const sockaddr_in6);
            let ip = Ipv6Addr::from(addr_in6.sin6_addr.s6_addr);
            let port = u16::from_be(addr_in6.sin6_port);
            Some(ParsedAddr::V6 { ip, port })
        }
        _ => Some(ParsedAddr::Other),
    }
}

/// IPv4-mapped IPv6 アドレス (::ffff:x.x.x.x) を IPv4 に正規化します。
pub fn normalize_ip(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                IpAddr::V4(v4)
            } else {
                IpAddr::V6(v6)
            }
        }
        other => other,
    }
}
