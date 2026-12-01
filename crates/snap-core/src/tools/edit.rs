//! `edit_file` 도구. 정확한 문자열 검색-치환 한 번.
//! 줄 번호는 쓰지 않음. 일치 0건·다건이면 이유로 실패.

use serde_json::Value;
use serde_json::json;

use crate::consts::arguments::NEW_KEY;
use crate::consts::arguments::OLD_KEY;
use crate::locale::file::FILE_EDIT_MULTIPLE;
use crate::locale::file::FILE_EDIT_NOT_FOUND;
use crate::locale::file::FILE_SCHEMA_NEW;
use crate::locale::file::FILE_SCHEMA_OLD;
use crate::locale::file::FILE_SCHEMA_PATH;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::guard::guarded_path;
use crate::tools::success;
use crate::tools::support::texts::edit_success_text;
use crate::tools::support::texts::empty_argument_failure;
use crate::tools::support::texts::missing_argument_failure;
use crate::tools::support::texts::read_failure;
use crate::tools::support::texts::write_failure;

/// `edit_file` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct EditFile;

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

    fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        let path = match guarded_path(context, arguments) {
            Ok(path) => path,
            Err(outcome) => return outcome,
        };
        let Some(old_string) = arguments.get(OLD_KEY).and_then(Value::as_str) else {
            return missing_argument_failure(OLD_KEY);
        };
        if old_string.is_empty() {
            return empty_argument_failure(OLD_KEY);
        }
        let Some(new_string) = arguments.get(NEW_KEY).and_then(Value::as_str) else {
            return missing_argument_failure(NEW_KEY);
        };
        let Ok(text) = std::fs::read_to_string(&path) else {
            return read_failure(&path);
        };
        let Some(edited) = replace_once(&text, old_string, new_string) else {
            return replace_failure(&text, old_string);
        };
        match crate::jsonc::write_text_atomic(&path, &edited) {
            Ok(()) => success(edit_success_text(&path)),
            Err(_) => write_failure(&path),
        }
    }
}

/// `old_string`을 정확히 한 번만 바꾼 본문. 일치가 하나가 아니면 없음.
/// 빈 값은 `execute`에서 먼저 거름.
fn replace_once(text: &str, old_string: &str, new_string: &str) -> Option<String> {
    let mut found = text.match_indices(old_string);
    if found.next().is_none() || found.next().is_some() {
        return None;
    }
    Some(text.replacen(old_string, new_string, 1))
}

/// 일치 횟수에 따른 실패 사유. 0건·다건 각각의 이유.
fn replace_failure(text: &str, old_string: &str) -> ToolOutcome {
    if text.contains(old_string) {
        return failure(FILE_EDIT_MULTIPLE.to_owned());
    }
    failure(FILE_EDIT_NOT_FOUND.to_owned())
}
