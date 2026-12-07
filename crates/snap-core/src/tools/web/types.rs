//! 웹 읽기 응답 타입. 필드만 담는 데이터 파일.

/// 모은 본문 한 덩어리. 바이트와 콘텐츠 타입을 함께 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchedResponse {
    /// 응답 본문 바이트.
    pub bytes: Vec<u8>,

    /// `content-type` 헤더 값. 없으면 없음.
    pub content_type: Option<String>,
}

impl FetchedResponse {
    /// 바이트와 콘텐츠 타입으로 응답 만듦.
    pub const fn new(bytes: Vec<u8>, content_type: Option<String>) -> Self {
        Self {
            bytes,
            content_type,
        }
    }
}
