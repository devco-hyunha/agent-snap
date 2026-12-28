//! SSRF 검증 통과 대상 타입. DNS 리바인딩(TOCTOU) 방지용 고정 주소를 담음.

use std::net::SocketAddr;

use reqwest::Url;

/// SSRF 검증을 통과한 URL과 고정 연결 주소 목록.
pub(super) struct ValidatedTarget {
    /// 검증 통과한 URL.
    pub(super) url: Url,
    /// `resolve_to_addrs`에 넘길 정규화 호스트 이름.
    pub(super) host: String,
    /// DNS 해석·검증이 끝난 연결 소켓 주소 목록(IP 리터럴이면 비어 있음).
    pub(super) addrs: Vec<SocketAddr>,
}
