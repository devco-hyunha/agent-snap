//! `find_declaration` 도구. 심볼 선언 위치. 파싱 실패 시 그립 폴백.

use serde_json::Value;
use serde_json::json;

mod run;

use crate::locale::symbol::SYMBOL_DESCRIPTION_DECLARATION;
use crate::locale::symbol::SYMBOL_SCHEMA_PATH;
use crate::locale::symbol::SYMBOL_SCHEMA_SYMBOL;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::symbol::find_declaration::run::find_declaration_outcome;

/// `find_declaration` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct FindDeclaration;

#[async_trait::async_trait]
impl Tool for FindDeclaration {
    fn name(&self) -> &str {
        "find_declaration"
    }

    fn description(&self) -> &str {
        SYMBOL_DESCRIPTION_DECLARATION.as_str()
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
        find_declaration_outcome(context, arguments)
    }
}
