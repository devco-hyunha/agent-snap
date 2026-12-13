//! 바인딩 주소별 인증 정책 판단. 루프백도 항상 인증, 외부 바인딩은 설정으로만 허용.

use std::net::IpAddr;

use crate::consts::server::LOOPBACK_ADDRESSES;
use crate::locale::server::AUTH_POLICY_NOT_LOOPBACK;
use crate::locale::server::AUTH_POLICY_TOKEN_REQUIRED;

/// 바인딩별 인증 정책.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindPolicy {
    /// 루프백 바인딩. 토큰이 있으면 토큰 판정을 거침.
    Loopback,

    /// 외부 바인딩. 켜기 설정이 켜진 때만 허용하고 토큰을 강제함.
    External,
}

/// 바인딩 정책 판단 실패 상태. 경로만 밝히고 값은 빼 둠.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindPolicyError {
    /// 주소를 IP로 해석하지 못함.
    UnparsableAddress,

    /// 외부 바인딩인데 켜기 설정이 꺼짐.
    ExternalNotAllowed,
}

impl std::fmt::Display for BindPolicyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnparsableAddress => write!(f, "{AUTH_POLICY_NOT_LOOPBACK}"),
            Self::ExternalNotAllowed => write!(f, "{AUTH_POLICY_TOKEN_REQUIRED}"),
        }
    }
}

/// 표준 오류 구현. 문구는 로케일 상수만 씀.
impl std::error::Error for BindPolicyError {}

/// 바인딩 주소를 해석해 인증 정책을 정함.
/// `127.0.0.1`·`::1`은 루프백, 그 외는 외부. 외부인데 `allow_external`이 꺼짐이면 거부.
pub fn bind_policy(
    bind_address: &str,
    allow_external: bool,
) -> Result<BindPolicy, BindPolicyError> {
    let address = bind_address
        .parse::<IpAddr>()
        .map_err(|_| BindPolicyError::UnparsableAddress)?;
    if LOOPBACK_ADDRESSES.contains(&address) {
        return Ok(BindPolicy::Loopback);
    }
    if !allow_external {
        return Err(BindPolicyError::ExternalNotAllowed);
    }
    Ok(BindPolicy::External)
}

/// 토큰을 강제하는 정책인지. 외부 바인딩일 때만 참.
pub const fn requires_token(policy: BindPolicy) -> bool {
    matches!(policy, BindPolicy::External)
}
