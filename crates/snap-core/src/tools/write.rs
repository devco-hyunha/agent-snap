//! `write_file` 도구. 파일 본문을 통째로 쓰고 부모 폴더를 만듦.
//! 부분 변경은 `edit_file`. 성공 안내에 그 사실을 붙임.

use serde_json::Value;
use serde_json::json;

use crate::consts::arguments::CONTENT_KEY;
use crate::locale::file::FILE_SCHEMA_CONTENT;
use crate::locale::file::FILE_SCHEMA_PATH;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::guard::guarded_path;
use crate::tools::success;
use crate::tools::support::texts::missing_argument_failure;
use crate::tools::support::texts::write_failure;
use crate::tools::support::texts::write_success_text;

/// `write_file` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct WriteFile;

impl Tool for WriteFile {
    fn name(&self) -> &str {
        "write_file"
    }

    fn description(&self) -> &str {
        "파일 본문을 통째로 바꿈. 부모 폴더가 없으면 만들고, 부분 변경은 edit_file을 사용함"
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": FILE_SCHEMA_PATH},
                "content": {"type": "string", "description": FILE_SCHEMA_CONTENT},
            },
            "required": ["path", "content"],
        })
    }

    fn executes_writes(&self) -> bool {
        true
    }

    fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        let path = match guarded_path(context, arguments) {
            Ok(path) => path,
            Err(outcome) => return outcome,
        };
        let Some(content) = arguments.get(CONTENT_KEY).and_then(Value::as_str) else {
            return missing_argument_failure(CONTENT_KEY);
        };
        let created = !path.exists();
        match crate::jsonc::write_text_atomic(&path, content) {
            Ok(()) => success(write_success_text(&path, created)),
            Err(_) => write_failure(&path),
        }
    }
}
