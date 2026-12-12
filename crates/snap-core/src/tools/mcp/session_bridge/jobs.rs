//! 브리지 스레드로 오가는 작업 편지 종류. 서버 왕복이 필요한 것만.

use crate::tools::ToolOutcome;

/// 브리지 스레드로 넘기는 작업 하나. 응답 채널을 함께 실음.
pub(crate) struct JobRequest {
    /// 작업 종류와 인자.
    pub kind: JobKind,
    /// 작업 결과를 돌려줄 응답 채널.
    pub reply: std::sync::mpsc::Sender<JobReply>,
}

/// 작업 종류 하나. 서버 왕복이 필요한 것만.
pub(crate) enum JobKind {
    /// 도구 목록 조회. 인자 없음.
    ListTools,
    /// 도구 호출 하나. 도구 이름과 인자 JSON.
    CallTool {
        /// 도구 이름. 서버가 밝힌 이름 그대로.
        name: String,
        /// 인자 JSON. 서버로 그대로 보냄.
        arguments: serde_json::Value,
    },
}

/// 작업 결과 하나. 종류에 맞는 값만.
pub(crate) enum JobReply {
    /// 도구 목록. 서버가 없으면 빈 목록.
    Tools(Vec<rmcp::model::Tool>),
    /// 도구 호출 결과.
    Outcome(ToolOutcome),
}
