//! 본문 스트림 규칙 처리 결과 타입. 필드만 둔 enum.
use super::script::StreamStop;

/// 규칙 처리 결과.
pub(crate) enum Step {
    /// 보낼 조각.
    Bytes(Vec<u8>),

    /// 규칙 종료. 연결 끊기 방식.
    Finished(StreamStop),
}
