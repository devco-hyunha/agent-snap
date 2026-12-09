//! 심볼 목록 결과 조립. 개수 줄과 잘림 표시를 붙이고 상한을 적용함.

use crate::consts::symbol::SYMBOL_MAX_OUTPUT_CHARS;
use crate::locale::symbol::SYMBOL_COUNT;
use crate::locale::symbol::SYMBOL_OMITTED;
use crate::tools::ToolOutcome;
use crate::tools::outcome::truncate_outcome;
use crate::tools::symbol::results::render::cap_items_limited;
use crate::tools::symbol::types::SymbolHit;

/// 심볼 위치 목록 결과를 상한 잘림과 함께 조립함. `max_items`는 표시 항목 수 상한.
#[must_use]
pub fn symbols_outcome(symbols: &[SymbolHit], max_items: usize) -> ToolOutcome {
    let (kept, omitted) = cap_items_limited(symbols, max_items);
    let mut lines: Vec<String> = vec![format!("{SYMBOL_COUNT}: {}", kept.len())];
    lines.extend(kept.iter().map(symbol_line));
    if omitted > 0 {
        lines.push(format!("{SYMBOL_OMITTED}: {omitted}"));
    }
    truncate_outcome(&lines.join("\n"), SYMBOL_MAX_OUTPUT_CHARS)
}

/// 심볼 한 줄 표시. 이름·종류·줄 범위를 붙임.
fn symbol_line(hit: &SymbolHit) -> String {
    format!(
        "{} {} {}-{}",
        hit.name,
        hit.kind,
        hit.start_line + 1,
        hit.end_line + 1
    )
}
