//! 리스너 점화 모듈. 설정을 받아 평문 HTTP 서버를 띄우고 라우트 5종을 배선함.
//! 신호 변환 정본은 `session`·`stream`·`approval`이 맡고 여기서는 조립만 함.
//! 토큰 수명은 `token`, 바인딩 판정은 `bind`, TLS 수락 리스너는 `tls_listener`가 맡음.
//! TLS 재료 관리는 `tls`(조립)·`tls_types`(종류)·`tls_cache`(파일)·`tls_issue`(발급)·`tls_config`(설정).
pub mod bind;
pub mod reply;
pub mod routes;
pub mod tls;
pub mod tls_cache;
pub mod tls_config;
pub mod tls_issue;
pub mod tls_listener;
pub mod tls_types;
pub mod token;

pub use bind::BindError;
pub use bind::BindSettings;
pub use bind::RunningServer;
pub use bind::ServerService;
pub use bind::start;
pub use tls::load_or_issue;
pub use tls_listener::TlsListener;
pub use tls_types::TlsError;
pub use tls_types::TlsMaterial;
pub use tls_types::TlsSettings;
pub use token::TokenPolicy;
pub use token::TokenPolicyError;
