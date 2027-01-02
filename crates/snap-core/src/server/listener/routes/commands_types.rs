//! 커스텀 슬래시 명령 조회 응답 타입 정의.

use serde::Serialize;

/// 단일 커스텀 슬래시 명령 항목.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CustomCommandEntry {
    /// 슬래시 접두 포함 명령 이름(예: `/review`).
    pub command: String,

    /// 명령 첫 줄 요약 설명.
    pub description: String,

    /// 실행 시 입력창·프롬프트에 채울 본문 내용.
    pub content: String,

    /// 명령 출처 구분(`project` 또는 `user`).
    pub source: &'static str,
}

/// 커스텀 슬래시 명령 목록 응답 본문.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CommandsListResponse {
    /// 우선순위 정렬된 커스텀 슬래시 명령 목록.
    pub commands: Vec<CustomCommandEntry>,
}
