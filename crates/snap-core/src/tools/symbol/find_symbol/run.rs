//! `find_symbol` 실행 경로. 인자 읽기→경계 검사→트리 탐색→폴백 순서만 맡음.

use serde_json::Value;

use crate::consts::arguments::SYMBOL_KEY;
use crate::consts::arguments::SYMBOL_KIND_KEY;
use crate::consts::symbol::SYMBOL_DEFAULT_MAX_ITEMS;
use crate::locale::guard::GUARD_SECRET_FILE;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::guard::guarded_path;
use crate::tools::guard::is_blocked_file;
use crate::tools::support::arguments::optional_string;
use crate::tools::support::texts::missing_argument_failure;
use crate::tools::symbol::results::render::not_found_failure;
use crate::tools::symbol::results::render::symbols_outcome;
use crate::tools::symbol::search::fallback::grep_symbol;
use crate::tools::symbol::search::tree::TreeOutcome;
use crate::tools::symbol::search::tree::search_symbol;

/// 심볼 이름 인자로 위치 탐색 결과를 만듦.
#[must_use]
pub fn find_symbol_outcome(context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
    let Some(symbol) = optional_string(arguments, SYMBOL_KEY) else {
        return missing_argument_failure(SYMBOL_KEY);
    };
    let path = match guarded_path(context, arguments) {
        Ok(path) => path,
        Err(outcome) => return outcome,
    };
    if is_blocked_file(&path) {
        return failure(GUARD_SECRET_FILE.to_owned());
    }
    let kind = optional_string(arguments, SYMBOL_KIND_KEY);
    let outcome = search_symbol(&path, symbol, kind);
    finish(&path, symbol, outcome)
}

/// 트리 탐색 결과를 성공·폴백 결과로 마무리.
fn finish(
    path: &std::path::Path,
    symbol: &str,
    outcome: TreeOutcome<crate::tools::symbol::types::SymbolHit>,
) -> ToolOutcome {
    if outcome.parsed && !outcome.hits.is_empty() {
        return symbols_outcome(&outcome.hits, SYMBOL_DEFAULT_MAX_ITEMS);
    }
    let Some(root) = path.parent() else {
        return not_found_failure();
    };
    let (lines, pattern_failure) = grep_symbol(root, symbol);
    if let Some("pattern_failed") = pattern_failure {
        return failure(crate::locale::symbol::SYMBOL_FALLBACK_PATTERN_FAILED.to_owned());
    }
    if lines.is_empty() {
        return not_found_failure();
    }
    crate::tools::symbol::results::render::fallback_outcome(
        &lines,
        !outcome.parsed,
        SYMBOL_DEFAULT_MAX_ITEMS,
    )
}
