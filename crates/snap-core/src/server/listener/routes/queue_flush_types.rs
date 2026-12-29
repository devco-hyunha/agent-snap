//! 큐 즉시 전달(`POST /sessions/{id}/queue/flush`) 요청·응답 타입 정의.

use serde::Deserialize;
use serde::Serialize;

/// 큐 즉시 전달 요청 본문(선택 필드).
#[derive(Debug, Default, Deserialize)]
pub(super) struct QueueFlushRequest {
    /// 실행에 사용할 모델 이름(선택).
    #[serde(default)]
    pub model: Option<String>,

    /// Plan 모드 여부(선택).
    #[serde(default)]
    pub plan_mode: Option<bool>,

    /// 클라이언트 낙관적 메시지 식별자(선택).
    #[serde(default)]
    pub client_id: Option<String>,
}

/// 큐 즉시 전달 응답 본문.
#[derive(Debug, Serialize)]
pub(super) struct QueueFlushResponse {
    /// 대상 세션 식별자.
    pub session_id: String,
    /// 큐 전달 실행 여부.
    pub flushed: bool,
    /// 전달된 큐 항목 개수.
    pub count: usize,
}

impl QueueFlushResponse {
    pub(super) fn empty(session_id: String) -> Self {
        Self {
            session_id,
            flushed: false,
            count: 0,
        }
    }
}
