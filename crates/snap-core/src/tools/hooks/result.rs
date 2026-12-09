//! 훅 실행 결과 타입. 통과·거부 두 갈래와 사유·사유 종류를 담음.

/// 실행된 훅 한 건의 결과 기록. 시험이 전·후 실행을 확인하는 창구.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HookOutcomeRecord {
    /// 훅이 걸린 이벤트 이름.
    pub event: String,

    /// 실행 결과(통과·거부).
    pub run: HookRun,
}

/// 훅 스크립트 실행 한 번의 결과. 실행 전 승인 거부는 이 파일 밖(`runner`)이 맡음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HookRun {
    /// 통과. 스크립트 결과 본문 한 줄을 함께 담음.
    Passed {
        /// 스크립트 최종 값 한 줄.
        summary: String,
    },

    /// 거부. 사유 한 줄과 거부 종류를 함께 담음.
    Denied {
        /// 모델에 넘기는 짧은 사유 한 줄.
        reason: String,

        /// 거부 종류. 관측 쪽이 문구가 아니라 종류로 갈림을 정함.
        kind: HookDenialKind,
    },
}

/// 훅 거부 사유의 종류. 문구가 아니라 종류로 판정할 때 씀.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookDenialKind {
    /// 승인 게이트 거부. 승인자 답, 표식 부재, 승인 대기 만료·취소, 승인자 미주입.
    Approval,

    /// 훅 실행 시간 상한 초과.
    Timeout,

    /// 훅 스크립트 엔진 기동·등록 실패.
    EngineFailure,

    /// 스크립트 결과가 거부 표식.
    ScriptDeny,

    /// 훅 입력 JSON 직렬화 실패.
    InputSerialization,
}
