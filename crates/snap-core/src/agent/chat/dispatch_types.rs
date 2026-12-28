//! 커맨드 실행 결과·실패 이유 타입 정의.

/// 실행 결과. 성공한 동작이나 실패 이유.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunOutcome {
    /// 모델 목록을 보여 주는 재료(설정 목록 + 조회 목록).
    ModelsListing(crate::agent::chat::ModelListing),

    /// 세션 목록을 보여 주는 재료(세션 ID 목록).
    SessionListing(Vec<String>),

    /// 세션 전환에 이어 간 세션 ID.
    SessionSwitched(String),

    /// `/compact` 압축 실행 결과. 알림 문구 목록을 함께 담음.
    Compacted(Vec<String>),

    /// `/help` 안내 문구 목록.
    Help(Vec<String>),

    /// 실행하지 않음(실행 지점이 아직 없거나 범위 밖).
    NotRun,

    /// 실행 실패 이유.
    Failed(RunFailure),
}

/// 실행 실패 이유. 값 대신 이유 종류만 담음.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunFailure {
    /// 지금 쓸 수 없는 커맨드(실행 지점 미연결).
    NotAvailable,

    /// 세션 지목 실패(범위 밖 또는 없음).
    SessionAddress,
}
