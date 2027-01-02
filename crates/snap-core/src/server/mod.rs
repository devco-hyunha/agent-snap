//! 서버 모듈. HTTP 전용 코드만 둠. 인증 판단은 `auth`, 세션 라우트는 `session`,
//! 스트리밍 표시 SSE는 `stream`, 승인 요청은 `approval`, 리스너 점화는 `listener`,
//! 실시간 감사 기록은 `audit`, 내장 터미널 브리지는 `terminal`이 맡음.
pub mod approval;
pub mod audit;
pub mod auth;
pub mod diff;
pub mod files;
pub mod listener;
pub mod session;
pub mod side;
pub mod sleep;
pub mod stream;
pub mod terminal;
