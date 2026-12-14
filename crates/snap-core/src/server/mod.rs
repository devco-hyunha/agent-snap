//! 서버 모듈. HTTP 전용 코드만 둠. 인증 판단은 `auth`, 세션 라우트는 `session`,
//! 스트리밍 표시 SSE는 `stream`, 승인 요청은 `approval`, 리스너 점화는 `listener`가 맡음.
pub mod approval;
pub mod auth;
pub mod listener;
pub mod session;
pub mod stream;
