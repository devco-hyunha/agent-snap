//! 스트림 오류 시험 묶음. 스트림·형식·가리기·길이 상한을 파일로 나눔.

mod format;
mod hidden;
mod limit;
mod replace;
mod stream;

use snap_core::llm::SseError;
use snap_core::llm::StreamState;

/// `error` 청크 payload로 스트림을 끝내고 오류를 돌려주는 흐름.
pub(super) fn stream_error_from(payload: &str) -> SseError {
    let mut stream = StreamState::new();
    let bytes = format!("data: {payload}\n\n").into_bytes();
    // 시험 실패로 밝히려는 자리라 unwrap 허용.
    #[allow(clippy::unwrap_used)]
    stream.push(&bytes).unwrap_err()
}
