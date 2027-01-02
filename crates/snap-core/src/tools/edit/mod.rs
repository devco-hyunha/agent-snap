//! `edit_file` 도구. 단일·다중 편집(`edits`)·`replace_all`·들여쓰기 완화 매칭·mtime 검사 지원.

pub(crate) mod read_state;
mod replace;

use serde_json::Value;
use serde_json::json;

use crate::locale::file::FILE_EXTERNALLY_MODIFIED;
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

use read_state::is_externally_modified;
use read_state::record_file_read;
use replace::apply_all;
use replace::preview_diff;

/// `edit_file` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct EditFile;

#[async_trait::async_trait]
impl Tool for EditFile {
    fn name(&self) -> &str {
        "edit_file"
    }

    fn description(&self) -> &str {
        "단일 또는 다중(edits) 문자열을 치환함. replace_all과 들여쓰기 완화 유일 매칭 지원"
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string", "description": FILE_SCHEMA_PATH},
                "old_string": {"type": "string", "description": FILE_SCHEMA_OLD},
                "new_string": {"type": "string", "description": FILE_SCHEMA_NEW},
                "replace_all": {"type": "boolean"},
                "edits": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "old_string": {"type": "string"},
                            "new_string": {"type": "string"},
                            "replace_all": {"type": "boolean"},
                        },
                        "required": ["old_string", "new_string"],
                    },
                },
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
        if is_externally_modified(&path) {
            return failure(FILE_EXTERNALLY_MODIFIED.to_owned());
        }
        let opened = OpenPath::from_guarded(context.working_dir, path.clone());
        let Ok(before) = opened.read_text() else {
            return failure(GUARD_OPEN_DENIED.to_owned());
        };
        let edited = match apply_all(&before, arguments) {
            Ok(text) => text,
            Err(outcome) => return outcome,
        };
        match opened.write_text(&edited) {
            Ok(()) => {
                record_file_read(&path);
                let diff = preview_diff(&before, &edited);
                let mut msg = edit_success_text(&path);
                if !diff.is_empty() {
                    msg = format!("{msg}\n```diff\n{diff}\n```");
                }
                if let Some(diag) = crate::tools::symbol::lsp::auto_diag::diagnose_after_edit(
                    context.session_id(),
                    &path,
                    &edited,
                ) {
                    msg = format!("{msg}\n{diag}");
                }
                if let Some(warn) =
                    crate::monitor::doc_watch::watch_written_document(context, &edited)
                {
                    msg = format!("{msg}\n{warn}");
                }
                success(msg)
            }
            Err(_) => failure(GUARD_OPEN_DENIED.to_owned()),
        }
    }
}
