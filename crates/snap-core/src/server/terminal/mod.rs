//! 터미널 모듈. 서버 코어에서 PTY를 만들고 WebSocket으로 프론트와 브리지함.
//! 클라이언트 명령 형식은 `types`, 쉘 고르기는 `shell`, PTY 수명은 `pty`, 브리지 루프는 `bridge`가 맡음.

pub mod bridge;
pub mod pty;
pub mod shell;
mod spawn;
pub mod types;
