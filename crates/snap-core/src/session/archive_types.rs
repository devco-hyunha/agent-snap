//! 아카이브 세션 요약 타입 정의.

/// 아카이브된 세션 요약.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ArchivedSessionInfo {
    /// 세션 식별자.
    pub id: String,
    /// 지정된 세션 이름(선택).
    pub name: Option<String>,
}
