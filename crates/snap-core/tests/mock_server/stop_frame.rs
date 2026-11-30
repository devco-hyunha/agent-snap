//! 종료 규칙을 본문 프레임으로 바꿈.
use std::task::Poll;

use axum::body::Bytes;
use http_body::Frame;

use super::script::StreamStop;

/// 종료 규칙을 본문 프레임으로 변환. End·Cut·Drop은 본문 끝 표시.
/// Abort는 끝 표시 없이 읽기 오류. 연결 정리는 서버 쪽.
pub(crate) fn frame_for_stop(
    stop: StreamStop,
) -> Poll<Option<Result<Frame<Bytes>, std::io::Error>>> {
    match stop {
        StreamStop::End | StreamStop::Cut | StreamStop::Drop => Poll::Ready(None),
        StreamStop::Abort => Poll::Ready(Some(Err(std::io::Error::new(
            std::io::ErrorKind::UnexpectedEof,
            "mock aborts response body",
        )))),
    }
}
