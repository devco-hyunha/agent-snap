//! `find_refs` 실행 경로. 참조 탐색과 폴백 분기만 맡음.

use serde_json::Value;

use crate::consts::arguments::SYMBOL_KEY;
use crate::consts::symbol::SYMBOL_DEFAULT_MAX_ITEMS;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::support::arguments::optional_string;
use crate::tools::support::texts::missing_argument_failure;
use crate::tools::symbol::results::render::not_found_failure;
use crate::tools::symbol::results::render::references_outcome;
use crate::tools::symbol::search::fallback::grep_symbol;
use crate::tools::symbol::search::tree::tree_outcome;
use crate::tools::symbol::types::ReferenceHit;

/// 심볼 참조 지점 결과를 만듦. 트리 한계 시 그립 폴백.
#[must_use]
pub fn find_refs_outcome(context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
    let Some(symbol) = optional_string(arguments, SYMBOL_KEY) else {
        return missing_argument_failure(SYMBOL_KEY);
    };
    let path = match crate::tools::guard::guarded_path(context, arguments) {
        Ok(path) => path,
        Err(outcome) => return outcome,
    };
    if crate::tools::guard::is_blocked_file(&path) {
        return crate::tools::failure(crate::locale::guard::GUARD_SECRET_FILE.to_owned());
    }
    let outcome = tree_outcome(&path, |text, language| {
        let tree = crate::tools::symbol::parser::scan::parse_tree(text, language)?;
        Some(
            crate::tools::symbol::parser::scan::find_reference_points(&tree, text, symbol)
                .into_iter()
                .map(|point| ReferenceHit {
                    path: path.display().to_string(),
                    line: point.row,
                    text: line_at(text, point.row).to_owned(),
                })
                .collect(),
        )
    });
    if outcome.parsed && !outcome.hits.is_empty() {
        return references_outcome(&outcome.hits);
    }
    let Some(root) = path.parent() else {
        return not_found_failure();
    };
    let (lines, pattern_failure) = grep_symbol(root, symbol);
    if let Some("pattern_failed") = pattern_failure {
        return crate::tools::failure(
            crate::locale::symbol::SYMBOL_FALLBACK_PATTERN_FAILED.to_owned(),
        );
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

/// 줄 번호로 파일 한 줄 본문을 얻음. 범위를 넘으면 빈 문자열.
fn line_at(text: &str, row: usize) -> &str {
    text.split('\n').nth(row).unwrap_or_default()
}
