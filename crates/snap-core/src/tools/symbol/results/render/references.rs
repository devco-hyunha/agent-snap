//! 참조 지점 목록 결과 조립. 개수 줄과 잘림 표시를 붙이고 상한을 적용함.

use crate::consts::symbol::SYMBOL_MAX_OUTPUT_CHARS;
use crate::locale::symbol::SYMBOL_COUNT;
use crate::locale::symbol::SYMBOL_OMITTED;
use crate::tools::ToolOutcome;
use crate::tools::outcome::truncate_outcome;
use crate::tools::symbol::results::render::cap_items;
use crate::tools::symbol::types::ReferenceHit;

/// 참조 지점 목록 결과를 상한 잘림과 함께 조립함.
#[must_use]
pub fn references_outcome(references: &[ReferenceHit]) -> ToolOutcome {
    let (kept, omitted) = cap_items(references);
    let mut lines: Vec<String> = vec![format!("{SYMBOL_COUNT}: {}", kept.len())];
    lines.extend(kept.iter().map(reference_line));
    if omitted > 0 {
        lines.push(format!("{SYMBOL_OMITTED}: {omitted}"));
    }
    truncate_outcome(&lines.join("\n"), SYMBOL_MAX_OUTPUT_CHARS)
}

/// 참조 한 줄 표시. 경로·줄·본문을 붙임.
fn reference_line(hit: &ReferenceHit) -> String {
    format!("{}:{}: {}", hit.path, hit.line + 1, hit.text)
}
