//! `file_diagnostics` 도구. 파일 진단 목록. LSP 온디맨드 구동.

use serde_json::Value;
use serde_json::json;

pub mod filter;
mod run;

use crate::locale::symbol::SYMBOL_DESCRIPTION_DIAGNOSTICS;
use crate::locale::symbol::SYMBOL_SCHEMA_MAX_ITEMS;
use crate::locale::symbol::SYMBOL_SCHEMA_MIN_SEVERITY;
use crate::locale::symbol::SYMBOL_SCHEMA_PATH;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::symbol::file_diagnostics::run::file_diagnostics_outcome;

/// `file_diagnostics` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct FileDiagnostics;

#[async_trait::async_trait]
impl Tool for FileDiagnostics {
    fn name(&self) -> &str {
        "file_diagnostics"
    }

    fn description(&self) -> &str {
        SYMBOL_DESCRIPTION_DIAGNOSTICS.as_str()
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": SYMBOL_SCHEMA_PATH},
                "min_severity": {"type": ["integer", "string"], "description": SYMBOL_SCHEMA_MIN_SEVERITY},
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
        file_diagnostics_outcome(context, arguments)
    }
}
