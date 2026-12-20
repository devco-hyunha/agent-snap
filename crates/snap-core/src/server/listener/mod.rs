//! 리스너 점화 모듈. 설정을 받아 평문 HTTP 서버를 띄우고 라우트 5종을 배선함.
//! 신호 변환 정본은 `session`·`stream`·`approval`, 토큰 수명·바인딩·TLS 재료는 각 파일이 맡음.
pub mod bind;
mod bind_error;
mod bind_server;
mod bind_settings;
pub mod reply;
pub mod routes;
pub mod tls;
pub mod token;

pub use bind::start;
pub use bind_error::BindError;
pub use bind_server::RunningServer;
pub use bind_server::ServerService;
pub use bind_settings::BindSettings;
pub use tls::listener::TlsListener;
pub use tls::load_or_issue;
pub use tls::types::TlsError;
pub use tls::types::TlsMaterial;
pub use tls::types::TlsSettings;
pub use token::TokenPolicy;
pub use token::TokenPolicyError;
