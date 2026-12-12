//! 웹 검색 결과 항목 타입. 필드만 담는 데이터 파일.

/// 검색 결과 한 건. 타이틀·링크·요약을 한 줄 요약 재료로 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    /// 결과 제목.
    pub title: String,

    /// 결과 링크 주소.
    pub link: String,

    /// 한 줄 요약.
    pub snippet: String,
}

impl SearchHit {
    /// 제목·링크·요약으로 결과 한 건 만듦.
    pub const fn new(title: String, link: String, snippet: String) -> Self {
        Self {
            title,
            link,
            snippet,
        }
    }
}
