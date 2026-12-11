//! 가짜 도구 재료. 이름·쓰기 여부·결과를 정해서 채운 도구 골격.

use serde_json::Value;
use serde_json::json;

use snap_core::tools::Tool;
use snap_core::tools::ToolContext;
use snap_core::tools::ToolOutcome;

/// 가짜 도구. 이름과 쓰기 여부, 결과를 정해서 채움.
pub struct FakeTool {
    /// 시험이 정한 도구 이름.
    pub name: String,

    /// 시험이 정한 쓰기·실행 여부.
    pub writes: bool,

    /// 시험이 정한 실행 결과.
    pub outcome: ToolOutcome,
}

impl FakeTool {
    /// 쓰기 여부와 결과를 정해 가짜 도구를 만듦.
    pub fn new(name: &str, writes: bool, outcome: ToolOutcome) -> Self {
        Self {
            name: name.to_owned(),
            writes,
            outcome,
        }
    }
}

#[async_trait::async_trait]
impl Tool for FakeTool {
    fn name(&self) -> &str {
        &self.name
    }

    fn description(&self) -> &str {
        "시험용 가짜 도구"
    }

    fn schema(&self) -> Value {
        json!({"type": "object", "properties": {"path": {"type": "string"}}})
    }

    fn executes_writes(&self) -> bool {
        self.writes
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, _context: &ToolContext<'_>, _arguments: &Value) -> ToolOutcome {
        self.outcome.clone()
    }
}

/// 빈 성공 결과. 도구 결과 생성을 쓰지 않고 만듦.
pub const fn empty_success() -> ToolOutcome {
    ToolOutcome::Success {
        content: String::new(),
    }
}
