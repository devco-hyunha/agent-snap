//! `read_file` 도구.

use serde_json::Value;
use serde_json::json;

use crate::consts::arguments::LIMIT_KEY;
use crate::consts::arguments::OFFSET_KEY;
use crate::consts::read::READ_DEFAULT_LIMIT;
use crate::locale::file::FILE_READ_OVER_LIMIT;
use crate::locale::file::FILE_SCHEMA_LIMIT;
use crate::locale::file::FILE_SCHEMA_OFFSET;
use crate::locale::file::FILE_SCHEMA_PATH;
use crate::locale::guard::GUARD_OPEN_DENIED;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::guard::OpenPath;
use crate::tools::guard::guarded_path;
use crate::tools::page::exceeds_read_limits;
use crate::tools::page::read_page;
use crate::tools::read_image::try_read_image;
use crate::tools::support::arguments::positive_number;
use crate::tools::support::texts::invalid_number_failure;

/// `read_file` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct ReadFile;

#[async_trait::async_trait]
impl Tool for ReadFile {
    fn name(&self) -> &str {
        "read_file"
    }

    fn description(&self) -> &str {
        "파일 텍스트를 읽음. 상한을 넘는 기본 읽기는 거부하고 offset·limit 구간·grep 안내를 남김"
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

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        let path = match guarded_path(context, arguments) {
            Ok(path) => path,
            Err(outcome) => return outcome,
        };
        if let Some(image_outcome) = try_read_image(&path) {
            return image_outcome;
        }
        let opened = OpenPath::from_guarded(context.working_dir, path.clone());
        let Ok(text) = opened.read_text() else {
            return failure(GUARD_OPEN_DENIED.to_owned());
        };
        crate::tools::edit::read_state::record_file_read(&path);
        let offset_given = arguments.get(OFFSET_KEY).is_some();
        let limit_given = arguments.get(LIMIT_KEY).is_some();
        if !offset_given && !limit_given && exceeds_read_limits(&text) {
            return failure(FILE_READ_OVER_LIMIT.to_owned());
        }
        let Some(offset) = positive_number(arguments, OFFSET_KEY, 1) else {
            return invalid_number_failure(OFFSET_KEY);
        };
        let Some(limit) = positive_number(arguments, LIMIT_KEY, READ_DEFAULT_LIMIT) else {
            return invalid_number_failure(LIMIT_KEY);
        };
        read_page(&text, offset, limit, limit_given)
    }
}
