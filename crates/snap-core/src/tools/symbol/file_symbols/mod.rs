//! `file_symbols` 도구. 파일 안 심볼 개요 목록. 파싱 실패 시 그립 폴백.

use serde_json::Value;
use serde_json::json;

mod run;

use crate::locale::symbol::SYMBOL_DESCRIPTION_OVERVIEW;
use crate::locale::symbol::SYMBOL_SCHEMA_MAX_ITEMS;
use crate::locale::symbol::SYMBOL_SCHEMA_PATH;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::symbol::file_symbols::run::file_symbols_outcome;

/// `file_symbols` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct FileSymbols;

#[async_trait::async_trait]
impl Tool for FileSymbols {
    fn name(&self) -> &str {
        "file_symbols"
    }

    fn description(&self) -> &str {
        SYMBOL_DESCRIPTION_OVERVIEW.as_str()
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": SYMBOL_SCHEMA_PATH},
                "max_items": {"type": ["integer", "string"], "description": SYMBOL_SCHEMA_MAX_ITEMS},
            },
            "required": ["path"],
        })
    }

    fn executes_writes(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        file_symbols_outcome(context, arguments)
    }
}
