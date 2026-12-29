//! 모델 목록 조회 응답 타입 정의(로직 분리).

use serde::Serialize;

/// 클라이언트에 노출하는 안전한 모델 요약 한 건.
#[derive(Serialize)]
pub(super) struct ModelSummary {
    /// 설정에 등록된 모델 이름.
    pub name: String,
    /// 서버 전송 모델 식별자.
    pub id: String,
    /// 소속 엔드포인트 이름(주소 원문 아님).
    pub endpoint: String,
    /// 컨텍스트 창 크기(토큰).
    pub context_window: u64,
}

/// 모델 목록 응답 본문.
#[derive(Serialize)]
pub(super) struct ModelsListResponse {
    /// 사용 가능한 모델 목록.
    pub models: Vec<ModelSummary>,
}
