//! `delete_file` 도구. 작업 폴더 경계·`.git` 차단·비밀 파일 차단 후 단일 파일 삭제.

use serde_json::Value;
use serde_json::json;

use crate::locale::file::FILE_DELETE_DONE;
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

/// `delete_file` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct DeleteFile;

#[async_trait::async_trait]
impl Tool for DeleteFile {
    fn name(&self) -> &str {
        "delete_file"
    }

    fn description(&self) -> &str {
        "작업 폴더 안 단일 파일을 삭제함. .git과 비밀 파일은 거부"
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": FILE_SCHEMA_PATH},
            },
            "required": ["path"],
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
        if !path.is_file() {
            return failure(GUARD_OPEN_DENIED.to_owned());
        }
        match std::fs::remove_file(&path) {
            Ok(()) => success(format!("{FILE_DELETE_DONE}: {}", path.display())),
            Err(_) => failure(GUARD_OPEN_DENIED.to_owned()),
        }
    }
}
