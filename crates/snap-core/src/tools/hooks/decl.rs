//! 훅 선언 타입. 이벤트 이름과 그 이벤트에 걸린 훅 목록을 담는 데이터만.

/// 이벤트에 걸린 훅 선언 한 덩어리.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookDecl {
    /// 이벤트 이름(`PreToolUse`·`PostToolUse`).
    pub event: String,

    /// 이 이벤트에 걸린 훅 목록. 선언 순서대로 실행됨.
    pub hooks: Vec<HookEntry>,
}

/// 훅 선언 하나. 스크립트 소스와 시간 상한 초.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookEntry {
    /// 훅 스크립트 소스(`rquickjs` 엔진 재사용 범위).
    pub script: String,

    /// 이 훅 실행 시간 상한 초. 0이면 상수 기본 상한을 씀.
    pub timeout_seconds: u64,
}
