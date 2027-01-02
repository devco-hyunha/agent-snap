//! `checkpoint` 도구 선언. `code`·`conversation`·`both` 3모드 되돌리기를 맡고 쓰기 판별은 참(승인 대상).

use serde_json::Value;
use serde_json::json;

use crate::consts::checkpoint::CHECKPOINT_ACTION_RESTORE;
use crate::consts::checkpoint::CHECKPOINT_MODE_BOTH;
use crate::consts::checkpoint::CHECKPOINT_MODE_CODE;
use crate::consts::checkpoint::CHECKPOINT_MODE_CONVERSATION;
use crate::locale::checkpoint::CHECKPOINT_DESCRIPTION;
use crate::locale::checkpoint::CHECKPOINT_SCHEMA_ACTION;
use crate::locale::checkpoint::CHECKPOINT_SCHEMA_MODE;
use crate::locale::checkpoint::CHECKPOINT_SCHEMA_TURN;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::checkpoint::mode::parse_restore_mode;
use crate::tools::checkpoint::mode::parse_turn_index;
use crate::tools::checkpoint::restore_with_mode;
use crate::tools::failure;

/// `checkpoint` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct CheckpointTool;

#[async_trait::async_trait]
impl Tool for CheckpointTool {
    fn name(&self) -> &str {
        "checkpoint"
    }

    fn description(&self) -> &str {
        CHECKPOINT_DESCRIPTION.as_str()
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "action": {"type": "string", "description": CHECKPOINT_SCHEMA_ACTION, "enum": [CHECKPOINT_ACTION_RESTORE]},
                "mode": {"type": "string", "description": CHECKPOINT_SCHEMA_MODE, "enum": [CHECKPOINT_MODE_CODE, CHECKPOINT_MODE_CONVERSATION, CHECKPOINT_MODE_BOTH]},
                "turn_index": {"type": "integer", "description": CHECKPOINT_SCHEMA_TURN, "minimum": 0},
            },
            "required": ["action"],
        })
    }

    fn executes_writes(&self) -> bool {
        true
    }

    fn records_checkpoint(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        if let Some(action) = arguments.get("action").and_then(Value::as_str)
            && action != CHECKPOINT_ACTION_RESTORE
        {
            return failure(CHECKPOINT_SCHEMA_ACTION.to_owned());
        }
        let mode = match parse_restore_mode(arguments) {
            Ok(mode) => mode,
            Err(message) => return failure(message.to_owned()),
        };
        let turn_index = parse_turn_index(arguments);
        restore_with_mode(context, mode, turn_index)
    }
}
