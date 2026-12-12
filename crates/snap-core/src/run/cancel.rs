//! 단발 실행 취소 토큰. 루프와 도구 실행이 함께 듣는 토큰 하나를 만듦.

use tokio_util::sync::CancellationToken;

/// 루프 실행에 쓸 취소 토큰 하나를 만듦.
#[must_use]
pub fn cancel_token() -> CancellationToken {
    CancellationToken::new()
}
