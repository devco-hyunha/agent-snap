//! 압축 결과 타입. 필드만 담고 로직은 두지 않음.

/// 2단 압축 전체 결과. 1단 잘라내기와 2단 요약, 재주입 사실을 한곳에 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompactOutcome {
    /// 1단에서 잘라낸 도구 결과 수.
    pub pruned: usize,

    /// 2단 요약 본문. 요약하지 않았으면 빈 문자열.
    pub summary: String,

    /// 요약에 붙인 제약 레지스트리 행 목록. 원문 그대로.
    pub constraints: Vec<String>,

    /// 지시 파일을 다시 실었는지.
    pub rules_reinjected: bool,
}

/// 압축 실패 형태. 값 대신 이유만 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompactFailure {
    /// 줄일 대화가 없음.
    NothingToDo,

    /// 요약 상한 초과, 백오프 대기 중.
    Backoff,

    /// 요약 응답이 템플릿에 맞지 않음.
    SummaryInvalid,

    /// 요약 후에도 한도를 넘음. 1단 폴백 결과를 함께 담음.
    StillOver {
        /// 1단 폴백으로 잘라낸 도구 결과 수.
        pruned: usize,
    },
}

/// 경량 출처 검증(SJC) 결과.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SjcVerdict {
    /// 출처 검증 통과 여부.
    pub grounded: bool,

    /// 원본 대화에서 찾지 못한 미검증 참조 목록.
    pub ungrounded: Vec<String>,
}

/// 세션별 압축 상태 영속 묶음.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PersistedCompactState {
    /// 요약 반복 제어 상태.
    pub attempts: crate::agent::chat::compact::attempts::AttemptState,

    /// 분리 보존된 제약 레지스트리.
    pub constraints: crate::agent::chat::compact::constraints::ConstraintRegistry,
}
