//! 스크립트 실행 값 타입. 호출 값·실행 결과·호출 기록 정의 한곳.

/// 스크립트 안 도구 함수가 Rust로 넘기는 호출 값.
#[derive(Debug, Clone)]
pub struct ToolCall {
    /// 호출된 도구 이름.
    pub name: String,

    /// 도구 인자 값. JS 객체를 JSON 값으로 바꾼 것.
    pub arguments: serde_json::Value,
}

impl ToolCall {
    /// 이름과 인자 값으로 호출 값 만듦.
    pub const fn new(name: String, arguments: serde_json::Value) -> Self {
        Self { name, arguments }
    }
}

/// 스크립트 실행 결과. 호출 목록은 `run_script`가 결과와 함께 묶음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScriptOutcome {
    /// 스크립트가 만든 최종 값 한 줄.
    Done {
        /// 컨텍스트에 올리는 요약 본문 한 줄.
        summary: String,
    },

    /// 한도 초과·스크립트 오류 한 줄 사유.
    Stopped {
        /// 모델에 넘기는 짧은 사유 한 줄.
        reason: String,
    },
}

/// 스크립트 안 도구 호출 한 번의 기록. 이름과 결과 본문을 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptCall {
    /// 호출된 도구 이름.
    pub name: String,

    /// 도구 결과 본문. `[execute]` 기록 줄을 만들 때 글자로 씀.
    pub text: String,
}
