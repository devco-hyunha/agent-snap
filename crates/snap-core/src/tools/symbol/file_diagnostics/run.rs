//! `file_diagnostics` 실행 경로. 진단 대기·심각도 필터·결과 조립만 맡음.

use serde_json::Value;

use crate::consts::arguments::MAX_ITEMS_KEY;
use crate::consts::arguments::MIN_SEVERITY_KEY;
use crate::consts::symbol::SYMBOL_DEFAULT_MAX_ITEMS;
use crate::consts::symbol::SYMBOL_DEFAULT_MIN_SEVERITY;
use crate::locale::guard::GUARD_SECRET_FILE;
use crate::locale::symbol::SYMBOL_DIAGNOSTICS_NO_SERVER;
use crate::locale::symbol::SYMBOL_DIAGNOSTICS_START_FAILED;
use crate::locale::symbol::SYMBOL_DIAGNOSTICS_TIMEOUT;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::guard::guarded_path;
use crate::tools::guard::is_blocked_file;
use crate::tools::support::arguments::positive_number;
use crate::tools::symbol::file_diagnostics::filter::filter_diagnostics;
use crate::tools::symbol::lsp::client::diagnostics_for_file;
use crate::tools::symbol::parser::languages::language_of_path;
use crate::tools::symbol::results::render::diagnostics_outcome;

/// 파일 진단 결과를 만듦. 서버 기동은 이 파일 언어로만(온디맨드).
#[must_use]
pub fn file_diagnostics_outcome(context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
    let path = match guarded_path(context, arguments) {
        Ok(path) => path,
        Err(outcome) => return outcome,
    };
    if is_blocked_file(&path) {
        return failure(GUARD_SECRET_FILE.to_owned());
    }
    let Some(language) = language_of_path(&path) else {
        return failure(SYMBOL_DIAGNOSTICS_NO_SERVER.to_owned());
    };
    let Some(text) = read_body(&path) else {
        return failure(SYMBOL_DIAGNOSTICS_NO_SERVER.to_owned());
    };
    let diagnostics = match diagnostics_for_file(context.session_id(), &path, &text, language) {
        Ok(found) => found,
        Err("timeout") => return failure(SYMBOL_DIAGNOSTICS_TIMEOUT.to_owned()),
        Err("server_missing") => return failure(SYMBOL_DIAGNOSTICS_NO_SERVER.to_owned()),
        Err(_) => return failure(SYMBOL_DIAGNOSTICS_START_FAILED.to_owned()),
    };
    let min_severity = positive_number(
        arguments,
        MIN_SEVERITY_KEY,
        SYMBOL_DEFAULT_MIN_SEVERITY as usize,
    )
    .map_or(SYMBOL_DEFAULT_MIN_SEVERITY, |value| {
        u8::try_from(value).unwrap_or(SYMBOL_DEFAULT_MIN_SEVERITY)
    });
    let max_items = positive_number(arguments, MAX_ITEMS_KEY, SYMBOL_DEFAULT_MAX_ITEMS)
        .unwrap_or(SYMBOL_DEFAULT_MAX_ITEMS);
    let (kept, filtered) = filter_diagnostics(&diagnostics, min_severity);
    diagnostics_outcome(&kept, filtered, max_items)
}

/// 파일 본문을 보호 열기로 읽음. 실패하면 없음.
fn read_body(path: &std::path::Path) -> Option<String> {
    let parent = path.parent()?;
    let opened = crate::tools::guard::OpenPath::from_guarded(parent, path.to_path_buf());
    opened.read_text().ok()
}
