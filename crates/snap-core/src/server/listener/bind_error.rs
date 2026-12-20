//! 리스너 점화 실패 이유. 값 대신 이유만 밝히고 문구는 로케일 상수만 씀.

use crate::server::listener::tls::types::TlsError;

/// 리스너 점화 실패 이유. 값은 밝히지 않음.
#[derive(Debug, PartialEq, Eq)]
pub enum BindError {
    /// 주소를 IP로 해석하지 못함.
    BadAddress,

    /// 외부 바인딩인데 켜기 설정이 꺼짐.
    ExternalNotAllowed,

    /// 외부 바인딩인데 토큰이 없음.
    TokenMissing,

    /// TLS 재료를 읽거나 발급하지 못함.
    TlsFailed,

    /// 수신 소스를 열지 못함.
    ListenFailed,
}

impl std::fmt::Display for BindError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use crate::locale::server;
        match self {
            Self::BadAddress => write!(f, "{}", server::BIND_ADDRESS_FAILED),
            Self::ExternalNotAllowed => write!(f, "{}", server::BIND_EXTERNAL_DISABLED),
            Self::TokenMissing => write!(f, "{}", server::BIND_TOKEN_REQUIRED),
            Self::TlsFailed => write!(f, "{}", server::BIND_TLS_FAILED),
            Self::ListenFailed => write!(f, "{}", server::BIND_LISTEN_FAILED),
        }
    }
}

/// 표준 오류 구현. 문구는 로케일 상수만 씀.
impl std::error::Error for BindError {}

/// 바인딩 정책 실패를 리스너 실패로 옮김.
impl From<crate::server::auth::policy::BindPolicyError> for BindError {
    fn from(error: crate::server::auth::policy::BindPolicyError) -> Self {
        match error {
            crate::server::auth::policy::BindPolicyError::UnparsableAddress => Self::BadAddress,
            crate::server::auth::policy::BindPolicyError::ExternalNotAllowed => {
                Self::ExternalNotAllowed
            }
        }
    }
}

/// TLS 준비 실패를 리스너 실패로 옮김.
impl From<TlsError> for BindError {
    fn from(_error: TlsError) -> Self {
        Self::TlsFailed
    }
}
