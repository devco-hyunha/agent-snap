//! `replace_symbol` 도구. 심볼 단위 코드 교체. 승인 게이트·체크포인트 연동.

use serde_json::Value;
use serde_json::json;

mod edit;
mod run;

use crate::locale::symbol::SYMBOL_DESCRIPTION_REPLACE;
use crate::locale::symbol::SYMBOL_SCHEMA_PATH;
use crate::locale::symbol::SYMBOL_SCHEMA_REPLACEMENT;
use crate::locale::symbol::SYMBOL_SCHEMA_SYMBOL;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::symbol::replace_symbol::run::replace_symbol_outcome;

/// `replace_symbol` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct ReplaceSymbol;

#[async_trait::async_trait]
impl Tool for ReplaceSymbol {
    fn name(&self) -> &str {
        "replace_symbol"
    }

    fn description(&self) -> &str {
        SYMBOL_DESCRIPTION_REPLACE.as_str()
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": SYMBOL_SCHEMA_PATH},
                "symbol": {"type": "string", "description": SYMBOL_SCHEMA_SYMBOL},
                "replacement": {"type": "string", "description": SYMBOL_SCHEMA_REPLACEMENT},
            },
            "required": ["path", "symbol", "replacement"],
        })
    }

    fn executes_writes(&self) -> bool {
        true
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        replace_symbol_outcome(context, arguments)
    }
}
