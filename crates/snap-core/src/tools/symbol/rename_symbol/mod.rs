//! `rename_symbol` 도구. 심볼 이름 바꾸기. 교체와 같은 승인 경로.

use serde_json::Value;
use serde_json::json;

mod run;
mod swap;

use crate::locale::symbol::SYMBOL_DESCRIPTION_RENAME;
use crate::locale::symbol::SYMBOL_SCHEMA_NEW_NAME;
use crate::locale::symbol::SYMBOL_SCHEMA_PATH;
use crate::locale::symbol::SYMBOL_SCHEMA_SYMBOL;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::symbol::rename_symbol::run::rename_symbol_outcome;

/// `rename_symbol` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct RenameSymbol;

#[async_trait::async_trait]
impl Tool for RenameSymbol {
    fn name(&self) -> &str {
        "rename_symbol"
    }

    fn description(&self) -> &str {
        SYMBOL_DESCRIPTION_RENAME.as_str()
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": SYMBOL_SCHEMA_PATH},
                "symbol": {"type": "string", "description": SYMBOL_SCHEMA_SYMBOL},
                "new_name": {"type": "string", "description": SYMBOL_SCHEMA_NEW_NAME},
            },
            "required": ["path", "symbol", "new_name"],
        })
    }

    fn executes_writes(&self) -> bool {
        true
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        rename_symbol_outcome(context, arguments)
    }
}
