//! 터미널 WebSocket 클라이언트 명령 형식. 입력과 리사이즈 두 가지 JSON 명령만 받음.

use serde::Deserialize;

/// 클라이언트가 보내는 명령. `kind` 필드로 입력·리사이즈를 구분함.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ClientCommand {
    /// 쉘에 보낼 입력 문자열.
    Input {
        /// 입력 데이터.
        data: String,
    },
    /// 터미널 크기에 맞춘 PTY 리사이즈.
    Resize {
        /// 새로 맞출 열 수.
        cols: u16,
        /// 새로 맞출 행 수.
        rows: u16,
    },
}
