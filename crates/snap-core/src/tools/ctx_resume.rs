//! `ctx_resume` 도구. 지정 `seq` 저널 행 원문을 2048B 창으로 단건 복원.

use serde_json::Value;
use serde_json::json;

use crate::consts::context::RESUME_CAP_BYTES;
use crate::context::JournalStore;
use crate::context::JsonlJournalStore;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::success;

/// 세션 저널 단건 원문 복원 도구.
pub struct CtxResume;

#[async_trait::async_trait]
impl Tool for CtxResume {
    fn name(&self) -> &str {
        "ctx_resume"
    }

    fn description(&self) -> &str {
        "지정 seq 번호의 세션 저널 원문을 복원(2048B 초과 시 offset으로 이어 읽기)"
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "seq": {"type": "integer", "minimum": 1, "description": "복원할 저널 순번"},
                "offset": {"type": "integer", "minimum": 0, "description": "시작 바이트 오프셋(선택)"}
            },
            "required": ["seq"]
        })
    }

    fn executes_writes(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        let Some(seq) = arguments.get("seq").and_then(Value::as_u64) else {
            return failure("seq 정수 인자가 필요함".to_owned());
        };
        let offset = arguments.get("offset").and_then(Value::as_u64).unwrap_or(0) as usize;
        let store = JsonlJournalStore::for_session(context.working_dir, context.session_id());
        let row = match store.get_by_seq(seq) {
            Ok(Some(row)) => row,
            Ok(None) => return failure(format!("seq {seq} 기록을 찾을 수 없음")),
            Err(err) => return failure(err.to_string()),
        };
        let total = row.body.len();
        if offset >= total {
            return success(format!("#{seq} (turn {}, {total}B) 끝", row.turn));
        }
        let start = floor_char_boundary(&row.body, offset);
        let end = floor_char_boundary(&row.body, (start + RESUME_CAP_BYTES).min(total));
        let slice = &row.body[start..end];
        if end < total {
            success(format!(
                "#{seq} (turn {}, {start}..{end}/{total}B, next offset={end}):\n{slice}",
                row.turn
            ))
        } else {
            success(format!("#{seq} (turn {}, {total}B):\n{slice}", row.turn))
        }
    }
}

/// UTF-8 문자 경계 이하로 바이트 인덱스 보정.
fn floor_char_boundary(text: &str, mut index: usize) -> usize {
    index = index.min(text.len());
    while index > 0 && !text.is_char_boundary(index) {
        index -= 1;
    }
    index
}
