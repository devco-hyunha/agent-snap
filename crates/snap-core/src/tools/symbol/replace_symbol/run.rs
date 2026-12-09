//! `replace_symbol` 실행 경로. 심볼 정의 블록 교체를 맡음.

use serde_json::Value;

use crate::consts::arguments::REPLACEMENT_KEY;
use crate::consts::arguments::SYMBOL_KEY;
use crate::locale::guard::GUARD_GIT_WRITE;
use crate::locale::guard::GUARD_OPEN_DENIED;
use crate::locale::guard::GUARD_SECRET_FILE;
use crate::locale::symbol::SYMBOL_EDIT_DONE;
use crate::locale::symbol::SYMBOL_REPLACE_NOT_FOUND;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::guard::OpenPath;
use crate::tools::guard::guarded_path;
use crate::tools::guard::is_blocked_file;
use crate::tools::guard::is_git_path;
use crate::tools::support::arguments::optional_string;
use crate::tools::support::texts::missing_argument_failure;
use crate::tools::symbol::replace_symbol::edit::replace_definition;

/// 심볼 단위 교체 결과를 만듦.
#[must_use]
pub fn replace_symbol_outcome(context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
    let path = match guarded_path(context, arguments) {
        Ok(path) => path,
        Err(outcome) => return outcome,
    };
    if is_blocked_file(&path) {
        return failure(GUARD_SECRET_FILE.to_owned());
    }
    if is_git_path(&path) {
        return failure(GUARD_GIT_WRITE.to_owned());
    }
    let Some(symbol) = optional_string(arguments, SYMBOL_KEY) else {
        return missing_argument_failure(SYMBOL_KEY);
    };
    let Some(replacement) = optional_string(arguments, REPLACEMENT_KEY) else {
        return missing_argument_failure(REPLACEMENT_KEY);
    };
    let opened = OpenPath::from_guarded(context.working_dir, path.clone());
    let Ok(text) = opened.read_text() else {
        return failure(GUARD_OPEN_DENIED.to_owned());
    };
    let Some(edited) = replace_definition(&path, &text, symbol, replacement) else {
        return failure(SYMBOL_REPLACE_NOT_FOUND.to_owned());
    };
    match opened.write_text(&edited) {
        Ok(()) => crate::tools::success(format!("{}: {SYMBOL_EDIT_DONE}", path.display())),
        Err(_) => failure(GUARD_OPEN_DENIED.to_owned()),
    }
}
