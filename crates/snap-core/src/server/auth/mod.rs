//! 서버 인증. 바인딩별 인증 정책은 `policy`, 토큰 판정은 `check`,
//! `Authorization: Bearer` 헤더 해석은 `header`, 자격 읽기 창구는 `credential`.
pub mod check;
pub mod credential;
pub mod header;
pub mod policy;

pub use check::token_decision;
pub use credential::AuthCredentialError;
pub use credential::auth_token_from_str;
pub use credential::read_auth_token;
pub use header::bearer_token;
pub use policy::BindPolicy;
pub use policy::BindPolicyError;
pub use policy::bind_policy;
pub use policy::requires_token;
