//! `write_file` 도구. 파일 본문을 통째로 쓰고 부모 폴더를 만듦.
//! 부분 변경은 `edit_file`. 성공 안내에 그 사실을 붙임.

use std::io::Write as _;

use serde_json::Value;
use serde_json::json;

use crate::consts::arguments::CONTENT_KEY;
use crate::locale::file::FILE_SCHEMA_CONTENT;
use crate::locale::file::FILE_SCHEMA_PATH;
use crate::locale::guard::GUARD_GIT_WRITE;
use crate::locale::guard::GUARD_OPEN_DENIED;
use crate::tools::OpenDenied;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::guard::OpenPath;
use crate::tools::guard::guarded_path;
use crate::tools::guard::is_git_path;
use crate::tools::success;
use crate::tools::support::texts::missing_argument_failure;
use crate::tools::support::texts::write_failure;
use crate::tools::support::texts::write_success_text;

/// `write_file` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct WriteFile;

#[async_trait::async_trait]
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
        let Some(content) = arguments.get(CONTENT_KEY).and_then(Value::as_str) else {
            return missing_argument_failure(CONTENT_KEY);
        };
        let created = !path.exists();
        if let Some(parent) = path.parent()
            && std::fs::create_dir_all(parent).is_err()
        {
            return write_failure(&path);
        }
        let opened = OpenPath::from_guarded(context.working_dir, path.clone());
        let write_result = if created {
            opened
                .create_exclusive()
                .and_then(|mut file| file.write_all(content.as_bytes()).map_err(|_| OpenDenied))
        } else {
            opened.write_text(content)
        };
        match write_result {
            Ok(()) => {
                let mut msg = write_success_text(&path, created);
                if let Some(diag) = crate::tools::symbol::lsp::auto_diag::diagnose_after_edit(
                    context.session_id(),
                    &path,
                    content,
                ) {
                    msg = format!("{msg}\n{diag}");
                }
                if let Some(warn) =
                    crate::monitor::doc_watch::watch_written_document(context, content)
                {
                    msg = format!("{msg}\n{warn}");
                }
                success(msg)
            }
            Err(_) => failure(GUARD_OPEN_DENIED.to_owned()),
        }
    }
}
