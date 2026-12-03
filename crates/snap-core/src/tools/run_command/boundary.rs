//! `run_command` 작업 디렉터리 경계 읽기.

use std::path::PathBuf;

use serde_json::Value;
use serde_json::json;

use crate::consts::arguments::PATH_KEY;
use crate::consts::arguments::WORKING_DIR_KEY;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::guard::guarded_root;
use crate::tools::support::arguments::optional_string;

/// `working_dir`을 `path` 키로 맞춰 `guarded_root` 정본으로 경계를 검사함.
pub(super) fn guarded_working_dir(
    context: &ToolContext<'_>,
    arguments: &Value,
) -> Result<PathBuf, ToolOutcome> {
    let root_args = match optional_string(arguments, WORKING_DIR_KEY) {
        Some(raw) if !raw.is_empty() => json!({ PATH_KEY: raw }),
        _ => json!({}),
    };
    guarded_root(context, &root_args)
}
