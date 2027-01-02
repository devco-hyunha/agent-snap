//! `find_refs` 도구. 심볼 참조 지점 목록. 트리 한계 시 그립 폴백.

use serde_json::Value;
use serde_json::json;

mod run;

use crate::locale::symbol::SYMBOL_DESCRIPTION_REFS;
use crate::locale::symbol::SYMBOL_SCHEMA_PATH;
use crate::locale::symbol::SYMBOL_SCHEMA_SYMBOL;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::symbol::find_refs::run::find_refs_outcome;

/// `find_refs` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct FindRefs;

#[async_trait::async_trait]
impl Tool for FindRefs {
    fn name(&self) -> &str {
        "find_refs"
    }

    fn description(&self) -> &str {
        SYMBOL_DESCRIPTION_REFS.as_str()
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "symbol": {"type": "string", "description": SYMBOL_SCHEMA_SYMBOL},
                "path": {"type": "string", "description": SYMBOL_SCHEMA_PATH},
            },
            "required": ["symbol"],
        })
    }

    fn executes_writes(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        find_refs_outcome(context, arguments)
    }
}
