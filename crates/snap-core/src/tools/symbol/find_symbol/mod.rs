//! `find_symbol` 도구. 이름으로 심볼 위치 찾기. 파싱 실패 시 그립 폴백.

pub(crate) mod run;

use serde_json::Value;
use serde_json::json;

use crate::locale::symbol::SYMBOL_DESCRIPTION_FIND;
use crate::locale::symbol::SYMBOL_SCHEMA_KIND;
use crate::locale::symbol::SYMBOL_SCHEMA_PATH;
use crate::locale::symbol::SYMBOL_SCHEMA_SYMBOL;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::symbol::find_symbol::run::find_symbol_outcome;

/// `find_symbol` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct FindSymbol;

#[async_trait::async_trait]
impl Tool for FindSymbol {
    fn name(&self) -> &str {
        "find_symbol"
    }

    fn description(&self) -> &str {
        SYMBOL_DESCRIPTION_FIND.as_str()
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "symbol": {"type": "string", "description": SYMBOL_SCHEMA_SYMBOL},
                "path": {"type": "string", "description": SYMBOL_SCHEMA_PATH},
                "kind": {"type": "string", "description": SYMBOL_SCHEMA_KIND},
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
        find_symbol_outcome(context, arguments)
    }
}
