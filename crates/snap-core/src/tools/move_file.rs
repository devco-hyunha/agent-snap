//! `move_file` 도구. 출발·도착 경로 모두 경계·`.git`·비밀 파일 차단 후 이동/이름 변경.

use serde_json::Value;
use serde_json::json;

use crate::locale::file::FILE_MOVE_DONE;
use crate::locale::file::FILE_SCHEMA_PATH;
use crate::locale::guard::GUARD_GIT_WRITE;
use crate::locale::guard::GUARD_OPEN_DENIED;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::guard::guarded_path;
use crate::tools::guard::is_git_path;
use crate::tools::success;

/// `move_file` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct MoveFile;

#[async_trait::async_trait]
impl Tool for MoveFile {
    fn name(&self) -> &str {
        "move_file"
    }

    fn description(&self) -> &str {
        "작업 폴더 안 파일의 경로를 이동하거나 이름을 바꿈. .git과 비밀 파일은 거부"
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "from": {"type": "string", "description": FILE_SCHEMA_PATH},
                "to": {"type": "string", "description": FILE_SCHEMA_PATH},
            },
            "required": ["from", "to"],
        })
    }

    fn executes_writes(&self) -> bool {
        true
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        let from_arg = json!({ "path": arguments.get("from").cloned().unwrap_or(Value::Null) });
        let to_arg = json!({ "path": arguments.get("to").cloned().unwrap_or(Value::Null) });
        let from = match guarded_path(context, &from_arg) {
            Ok(path) => path,
            Err(outcome) => return outcome,
        };
        let to = match guarded_path(context, &to_arg) {
            Ok(path) => path,
            Err(outcome) => return outcome,
        };
        if is_git_path(&from) || is_git_path(&to) {
            return failure(GUARD_GIT_WRITE.to_owned());
        }
        if let Some(parent) = to.parent()
            && std::fs::create_dir_all(parent).is_err()
        {
            return failure(GUARD_OPEN_DENIED.to_owned());
        }
        match std::fs::rename(&from, &to) {
            Ok(()) => success(format!(
                "{FILE_MOVE_DONE}: {} -> {}",
                from.display(),
                to.display()
            )),
            Err(_) => failure(GUARD_OPEN_DENIED.to_owned()),
        }
    }
}
