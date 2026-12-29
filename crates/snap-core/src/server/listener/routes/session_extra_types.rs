//! 아카이브 조회·복원·세션 분기 HTTP 요청·응답 타입.

use serde::Deserialize;
use serde::Serialize;

use crate::session::ArchivedSessionInfo;

/// 아카이브 세션 목록 응답.
#[derive(Debug, Serialize)]
pub struct ArchivedSessionsResponse {
    /// 아카이브된 세션 요약 목록.
    pub sessions: Vec<ArchivedSessionInfo>,
}

/// 아카이브 복원 응답.
#[derive(Debug, Serialize)]
pub struct RestoreSessionResponse {
    /// 복원된 세션 식별자.
    pub session_id: String,
    /// 복원 성공 여부.
    pub restored: bool,
}

/// 세션 분기 요청 본문.
#[derive(Debug, Default, Deserialize)]
pub struct ForkSessionRequest {
    /// 복사할 최대 턴 수(미지정 시 전체 복사).
    #[serde(default)]
    pub max_turns: Option<usize>,
}

/// 세션 분기 응답.
#[derive(Debug, Serialize)]
pub struct ForkSessionResponse {
    /// 새로 생성된 분기 세션 식별자.
    pub session_id: String,
}
