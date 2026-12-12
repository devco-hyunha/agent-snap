//! `checkpoint` 도구 선언. 되돌리기 동작만 맡고 쓰기 판별은 참(승인 대상).
//!
//! 실행은 승인 통과 뒤에만 일어나므로 도구 안에는 거부 경로 없음.

use serde_json::Value;
use serde_json::json;

use crate::consts::checkpoint::CHECKPOINT_ACTION_RESTORE;
use crate::locale::checkpoint::CHECKPOINT_DESCRIPTION;
use crate::locale::checkpoint::CHECKPOINT_SCHEMA_ACTION;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::checkpoint::restore_now;

/// `checkpoint` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct CheckpointTool;

#[async_trait::async_trait]
impl Tool for CheckpointTool {
    fn name(&self) -> &str {
        "checkpoint"
    }

    fn description(&self) -> &str {
        CHECKPOINT_DESCRIPTION
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "action": {"type": "string", "description": CHECKPOINT_SCHEMA_ACTION, "enum": [CHECKPOINT_ACTION_RESTORE]},
            },
            "required": ["action"],
        })
    }

    fn executes_writes(&self) -> bool {
        true
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, _arguments: &Value) -> ToolOutcome {
        restore_now(context)
    }
}
