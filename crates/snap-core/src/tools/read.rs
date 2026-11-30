//! `read_file` 도구.

use serde_json::Value;
use serde_json::json;

use crate::consts::arguments::LIMIT_KEY;
use crate::consts::arguments::OFFSET_KEY;
use crate::consts::read::READ_DEFAULT_LIMIT;
use crate::locale::file::FILE_SCHEMA_LIMIT;
use crate::locale::file::FILE_SCHEMA_OFFSET;
use crate::locale::file::FILE_SCHEMA_PATH;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::guard::guarded_path;
use crate::tools::page::read_page;
use crate::tools::support::arguments::positive_number;
use crate::tools::support::texts::invalid_number_failure;
use crate::tools::support::texts::read_failure;

/// `read_file` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct ReadFile;

impl Tool for ReadFile {
    fn name(&self) -> &str {
        "read_file"
    }

    fn description(&self) -> &str {
        "파일 텍스트를 읽음. 한 번에 읽는 줄 수와 바이트 상한이 있고 offset·limit으로 구간을 고름"
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": FILE_SCHEMA_PATH},
                "offset": {"type": ["integer", "string"], "description": FILE_SCHEMA_OFFSET},
                "limit": {"type": ["integer", "string"], "description": FILE_SCHEMA_LIMIT},
            },
            "required": ["path"],
        })
    }

    fn executes_writes(&self) -> bool {
        false
    }

    fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        let path = match guarded_path(context, arguments) {
            Ok(path) => path,
            Err(outcome) => return outcome,
        };
        let Ok(text) = std::fs::read_to_string(&path) else {
            return read_failure(&path);
        };
        let Some(offset) = positive_number(arguments, OFFSET_KEY, 1) else {
            return invalid_number_failure(OFFSET_KEY);
        };
        let limit_given = arguments.get(LIMIT_KEY).is_some();
        let Some(limit) = positive_number(arguments, LIMIT_KEY, READ_DEFAULT_LIMIT) else {
            return invalid_number_failure(LIMIT_KEY);
        };
        read_page(&text, offset, limit, limit_given)
    }
}
