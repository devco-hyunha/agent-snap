//! 웹 요청 SSRF 차단 IPv4·IPv6 대역 정책 판정.

use std::net::IpAddr;
use std::net::Ipv4Addr;
use std::net::Ipv6Addr;

/// 정책에 따라 IP 주소 차단 여부를 확인함.
pub(super) fn is_blocked_ip(ip: IpAddr, allow_loopback: bool) -> bool {
    match ip {
        IpAddr::V4(v4) => is_blocked_ipv4(v4, allow_loopback),
        IpAddr::V6(v6) => is_blocked_ipv6(v6, allow_loopback),
    }
}

/// IPv4 SSRF 차단 대역 판정(`0.0.0.0/8`, CGNAT `100.64.0.0/10`, 사설·링크로컬·루프백 등).
fn is_blocked_ipv4(ip: Ipv4Addr, allow_loopback: bool) -> bool {
    if ip.is_loopback() {
        return !allow_loopback;
    }
    let [a, b, _, _] = ip.octets();
    let is_this_network = a == 0;
    let is_cgnat = a == 100 && (64..=127).contains(&b);
    is_this_network
        || is_cgnat
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_unspecified()
        || ip.is_broadcast()
        || ip.is_multicast()
}

/// IPv6 SSRF 차단 대역 판정(루프백, IPv4 매핑·호환, NAT64 `64:ff9b::/96`, ULA, 링크로컬 포함).
fn is_blocked_ipv6(ip: Ipv6Addr, allow_loopback: bool) -> bool {
    if ip.is_loopback() {
        return !allow_loopback;
    }
    if let Some(mapped) = ip.to_ipv4_mapped().or_else(|| ip.to_ipv4()) {
        return is_blocked_ipv4(mapped, allow_loopback);
    }
    let segs = ip.segments();
    let is_nat64 = segs[0] == 0x0064
        && segs[1] == 0xff9b
        && segs[2] == 0
        && segs[3] == 0
        && segs[4] == 0
        && segs[5] == 0;
    let is_ula = (segs[0] & 0xfe00) == 0xfc00;
    let is_link_local = (segs[0] & 0xffc0) == 0xfe80;
    is_nat64 || is_ula || is_link_local || ip.is_unspecified() || ip.is_multicast()
}
