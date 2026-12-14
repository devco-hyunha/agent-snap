//! 토큰 수명 정책. 기본은 고정 토큰, 설정으로 시작마다 재발급을 켤 수 있음(결정 75).
//! 토큰을 바꾸면 전 세션 무효화: 라우트는 요청마다 이 정책의 현재 토큰과 비교함.
//! 근거: `.local/research/2026-12-14-04-leak-research.md` 질문 A.

use std::path::Path;

use crate::config::SecretString;
use crate::server::auth::credential::read_auth_token;
use crate::server::auth::policy::BindPolicy;

/// 재발급 토큰 바이트 수. 32바이트를 16진수 64글자로 담음.
pub const TOKEN_HEX_BYTES: usize = 32;

/// 토큰 정책 생성 실패 이유. 토큰 값은 밝히지 않음.
#[derive(Debug, PartialEq, Eq)]
pub enum TokenPolicyError {
    /// 외부 바인딩인데 토큰이 없음.
    TokenMissing,

    /// 토큰을 자격 창구에서 읽지 못함.
    CredentialFailed,

    /// 재발급용 난수를 만들지 못함.
    RandomFailed,
}

impl std::fmt::Display for TokenPolicyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TokenMissing => write!(f, "{}", crate::locale::server::BIND_TOKEN_REQUIRED),
            Self::CredentialFailed => {
                write!(f, "{}", crate::locale::server::TOKEN_CREDENTIAL_FAILED)
            }
            Self::RandomFailed => write!(f, "{}", crate::locale::server::TOKEN_RANDOM_FAILED),
        }
    }
}

/// 표준 오류 구현. 문구는 로케일 상수만 씀.
impl std::error::Error for TokenPolicyError {}

/// 토큰 수명 정책. 요청마다 현재 토큰을 내어 비교에 씀.
#[derive(Clone)]
pub struct TokenPolicy {
    /// 현재 기대 토큰. 토큰을 바꾸면 새 값으로 교체되고 전 세션이 무효화됨.
    token: SecretString,
}

impl std::fmt::Debug for TokenPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // 토큰 값은 어디에도 내지 않음.
        write!(f, "TokenPolicy(가려짐)")
    }
}

impl TokenPolicy {
    /// 설정과 자격 창구로 토큰 정책을 정함.
    /// 고정 모드: 자격 파일·환경 변수에서 읽음. 재발급 모드: 시작마다 새 난수 토큰.
    /// 외부 바인딩이면 토큰이 꼭 있어야 함(결정 75).
    pub fn new(
        policy: BindPolicy,
        rotate: bool,
        config_dir: &Path,
    ) -> Result<Self, TokenPolicyError> {
        if rotate {
            return Ok(Self::with_token(SecretString::new(random_token()?)));
        }
        let token = read_auth_token(config_dir).map_err(|_| TokenPolicyError::CredentialFailed)?;
        Self::checked(token, policy)
    }

    /// 토큰을 넣고 바인딩 정책을 확인함. 외부 바인딩인데 토큰이 없으면 거부.
    pub fn checked(token: SecretString, policy: BindPolicy) -> Result<Self, TokenPolicyError> {
        if crate::server::auth::policy::requires_token(policy) && token.expose().is_empty() {
            return Err(TokenPolicyError::TokenMissing);
        }
        Ok(Self { token })
    }

    /// 주어진 토큰으로 정책을 만듦(시험·조립용). 정책 확인은 하지 않음.
    #[must_use]
    pub const fn with_token(token: SecretString) -> Self {
        Self { token }
    }

    /// 토큰이 있는지. 외부 바인딩 시작 거부 판정에 씀.
    #[must_use]
    pub fn has_token(&self) -> bool {
        !self.token.expose().is_empty()
    }

    /// 현재 기대 토큰. 라우트 가드에 그대로 넘김.
    #[must_use]
    pub const fn token(&self) -> &SecretString {
        &self.token
    }
}

/// 시작마다 재발급할 난수 토큰 하나를 만듦. 값은 로그에 남기지 않음.
pub fn random_token() -> Result<String, TokenPolicyError> {
    let mut bytes = [0u8; TOKEN_HEX_BYTES];
    getrandom::fill(&mut bytes).map_err(|_| TokenPolicyError::RandomFailed)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}
