//! MCP 도구 실행 브리지. 세션과 그 작업 루프를 전용 스레드 런타임에 상주시키고
//! 도구 목록 조회·호출을 그 런타임으로 보냄.
//! 도구 실행은 동기 계약이라 세션을 부른 런타임에서 부르면 작업 루프가 멈추므로
//! 전용 스레드 런타임 하나에서 돌리고, 요청·결과만 채널로 오가게 함.
//!

pub mod connect;
mod jobs;
mod window;
mod worker;

pub use connect::connect;
pub use window::BridgeSession;
