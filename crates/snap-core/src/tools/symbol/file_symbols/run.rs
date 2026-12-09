//! `file_symbols` 실행 경로. 파일 전체 심볼 정의 목록만 맡음.

use serde_json::Value;

use crate::consts::arguments::MAX_ITEMS_KEY;
use crate::consts::symbol::SYMBOL_DEFAULT_MAX_ITEMS;
use crate::locale::guard::GUARD_SECRET_FILE;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::guard::guarded_path;
use crate::tools::guard::is_blocked_file;
use crate::tools::support::arguments::positive_number;
use crate::tools::symbol::parser::languages::cached_language;
use crate::tools::symbol::parser::languages::language_of_path;
use crate::tools::symbol::parser::scan::collect_definitions;
use crate::tools::symbol::parser::scan::parse_tree;
use crate::tools::symbol::results::render::fallback_outcome;
use crate::tools::symbol::results::render::symbols_outcome;
use crate::tools::symbol::search::tree::tree_outcome;

/// 파일 심볼 개요 결과를 만듦. 파싱 실패 시 폴백 표시.
#[must_use]
pub fn file_symbols_outcome(context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
    let path = match guarded_path(context, arguments) {
        Ok(path) => path,
        Err(outcome) => return outcome,
    };
    if is_blocked_file(&path) {
        return failure(GUARD_SECRET_FILE.to_owned());
    }
    let max_items = positive_number(arguments, MAX_ITEMS_KEY, SYMBOL_DEFAULT_MAX_ITEMS)
        .unwrap_or(SYMBOL_DEFAULT_MAX_ITEMS);
    file_symbols_tree(&path, max_items)
}

/// 트리 경로. 파일 전체 정의 목록을 스캔하고 실패 시 폴백으로 넘김.
fn file_symbols_tree(path: &std::path::Path, max_items: usize) -> ToolOutcome {
    let has_parser = language_of_path(path).is_some_and(|name| cached_language(name).is_some());
    if !has_parser {
        return fallback_outcome(&[], true, max_items);
    }
    let outcome = tree_outcome(path, |text, language| {
        let tree = parse_tree(text, language)?;
        Some(
            collect_definitions(&tree, text)
                .into_iter()
                .map(crate::tools::symbol::types::SymbolHit::from)
                .collect(),
        )
    });
    if !outcome.parsed {
        return fallback_outcome(&[], true, max_items);
    }
    symbols_outcome(&outcome.hits, max_items)
}
