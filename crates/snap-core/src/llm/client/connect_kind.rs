//! 헤더 전 연결 종류 표시 이름. 종류 6종 매핑만 둠.

use crate::llm::PreHeaderConnectKind;
use crate::locale::transport::CONNECT_KIND_CONNECT_TIMEOUT;
use crate::locale::transport::CONNECT_KIND_DNS;
use crate::locale::transport::CONNECT_KIND_PROXY;
use crate::locale::transport::CONNECT_KIND_REFUSED;
use crate::locale::transport::CONNECT_KIND_RESET;
use crate::locale::transport::CONNECT_KIND_TLS;

/// 헤더 전 연결 종류를 오류 문구에 쓸 표시 이름으로 고르는 매핑.
pub(super) fn display_name(kind: PreHeaderConnectKind) -> &'static str {
    match kind {
        PreHeaderConnectKind::Dns => CONNECT_KIND_DNS.as_str(),
        PreHeaderConnectKind::Refused => CONNECT_KIND_REFUSED.as_str(),
        PreHeaderConnectKind::ConnectTimeout => CONNECT_KIND_CONNECT_TIMEOUT.as_str(),
        PreHeaderConnectKind::Reset => CONNECT_KIND_RESET.as_str(),
        PreHeaderConnectKind::Tls => CONNECT_KIND_TLS.as_str(),
        PreHeaderConnectKind::Proxy => CONNECT_KIND_PROXY.as_str(),
    }
}
