//! `edit_file` 도구. 정확한 문자열 검색-치환 한 번.
//! 줄 번호는 쓰지 않음. 일치 0건·다건이면 이유로 실패.

mod replace;

use serde_json::Value;
use serde_json::json;

use crate::consts::arguments::NEW_KEY;
use crate::consts::arguments::OLD_KEY;
use crate::locale::file::FILE_SCHEMA_NEW;
use crate::locale::file::FILE_SCHEMA_OLD;
use crate::locale::file::FILE_SCHEMA_PATH;
use crate::locale::guard::GUARD_GIT_WRITE;
use crate::locale::guard::GUARD_OPEN_DENIED;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::guard::OpenPath;
use crate::tools::guard::guarded_path;
use crate::tools::guard::is_git_path;
use crate::tools::success;
use crate::tools::support::texts::edit_success_text;
use crate::tools::support::texts::empty_argument_failure;
use crate::tools::support::texts::missing_argument_failure;

use replace::replace_failure;
use replace::replace_once;

/// `edit_file` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct EditFile;

#[async_trait::async_trait]
impl Tool for EditFile {
    fn name(&self) -> &str {
        "edit_file"
    }

    fn description(&self) -> &str {
        "old_string을 정확히 한 번 찾아 new_string으로 바꿈. 일치가 없거나 여러 번이면 실패"
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": FILE_SCHEMA_PATH},
                "old_string": {"type": "string", "description": FILE_SCHEMA_OLD},
                "new_string": {"type": "string", "description": FILE_SCHEMA_NEW},
            },
            "required": ["path", "old_string", "new_string"],
        })
    }

    fn executes_writes(&self) -> bool {
        true
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        let path = match guarded_path(context, arguments) {
            Ok(path) => path,
            Err(outcome) => return outcome,
        };
        if is_git_path(&path) {
            return failure(GUARD_GIT_WRITE.to_owned());
        }
        let Some(old_string) = arguments.get(OLD_KEY).and_then(Value::as_str) else {
            return missing_argument_failure(OLD_KEY);
        };
        if old_string.is_empty() {
            return empty_argument_failure(OLD_KEY);
        }
        let Some(new_string) = arguments.get(NEW_KEY).and_then(Value::as_str) else {
            return missing_argument_failure(NEW_KEY);
        };
        let opened = OpenPath::from_guarded(context.working_dir, path.clone());
        let Ok(text) = opened.read_text() else {
            return failure(GUARD_OPEN_DENIED.to_owned());
        };
        let Some(edited) = replace_once(&text, old_string, new_string) else {
            return replace_failure(&text, old_string);
        };
        match opened.write_text(&edited) {
            Ok(()) => success(edit_success_text(&path)),
            Err(_) => failure(GUARD_OPEN_DENIED.to_owned()),
        }
    }
}
