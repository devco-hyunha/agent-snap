//! chunked 프래이밍 읽기 결과 타입 정의. 조각·끝 표시·대기 넘김만 담음.

/// 응답 본문 읽기 결과.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ChunkRead {
    /// 조각을 받음.
    Chunk(Vec<u8>),

    /// chunked 끝 표시.
    End,

    /// 지정한 대기 시간을 넘김.
    Timeout,
}
