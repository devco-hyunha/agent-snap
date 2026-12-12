//! 심볼 결과 표시 조립. 결과 본문 한 곳 정본: 상한 잘림과 폴백 표시 문구를 붙임.
//! 심볼·참조·진단 목록은 `results/render/`의 형식별 파일이 각각 맡음.

pub(crate) mod diagnostics;
pub(crate) mod references;
pub(crate) mod symbols;

pub(crate) use diagnostics::diagnostics_outcome;
pub(crate) use references::references_outcome;
pub(crate) use symbols::symbols_outcome;

use crate::consts::symbol::SYMBOL_MAX_ITEMS;
use crate::consts::symbol::SYMBOL_MAX_OUTPUT_CHARS;
use crate::locale::symbol::SYMBOL_FALLBACK_PARSE;
use crate::locale::symbol::SYMBOL_FALLBACK_TEXT;
use crate::locale::symbol::SYMBOL_NOT_FOUND;
use crate::locale::symbol::SYMBOL_OMITTED;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::outcome::truncate_outcome;

/// 텍스트 검색 기반 폴백 결과를 표시와 함께 조립함. `max_items`는 표시 항목 수 상한.
#[must_use]
pub fn fallback_outcome(lines: &[String], parse_failed: bool, max_items: usize) -> ToolOutcome {
    let mark = if parse_failed {
        SYMBOL_FALLBACK_PARSE
    } else {
        SYMBOL_FALLBACK_TEXT
    };
    let (kept, omitted) = cap_items_limited(lines, max_items);
    let mut body = vec![mark.to_owned()];
    body.extend(kept.iter().cloned());
    if omitted > 0 {
        body.push(format!("{SYMBOL_OMITTED}: {omitted}"));
    }
    truncate_outcome(&body.join("\n"), SYMBOL_MAX_OUTPUT_CHARS)
}

/// 심볼 미검출 실패 결과.
#[must_use]
pub fn not_found_failure() -> ToolOutcome {
    failure(SYMBOL_NOT_FOUND.to_owned())
}

/// 상한을 넘는 항목을 자름. 잘린 개수를 함께 돌려줌.
pub(crate) fn cap_items<T>(items: &[T]) -> (&[T], usize) {
    cap_items_limited(items, SYMBOL_MAX_ITEMS)
}

/// 항목 수 상한을 반영해 자름. 잘린 개수를 함께 돌려줌.
pub(crate) fn cap_items_limited<T>(items: &[T], max_items: usize) -> (&[T], usize) {
    let keep = items.len().min(max_items);
    (&items[..keep], items.len().saturating_sub(keep))
}
