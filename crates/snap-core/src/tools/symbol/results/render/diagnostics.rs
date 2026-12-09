//! 진단 목록 결과 조립. 심각도 필터 안내와 잘림 표시를 붙이고 상한을 적용함.

use crate::consts::symbol::SYMBOL_MAX_OUTPUT_CHARS;
use crate::locale::symbol::SYMBOL_DIAGNOSTICS_COUNT;
use crate::locale::symbol::SYMBOL_DIAGNOSTICS_FILTER;
use crate::locale::symbol::SYMBOL_OMITTED;
use crate::tools::ToolOutcome;
use crate::tools::outcome::truncate_outcome;
use crate::tools::symbol::results::render::cap_items_limited;
use crate::tools::symbol::types::DiagnosticHit;

/// 진단 목록 결과를 심각도 필터 안내와 함께 조립함. `max_items`는 표시 항목 수 상한.
#[must_use]
pub fn diagnostics_outcome(
    diagnostics: &[DiagnosticHit],
    filtered: bool,
    max_items: usize,
) -> ToolOutcome {
    let (kept, omitted) = cap_items_limited(diagnostics, max_items);
    let mut lines: Vec<String> = vec![format!("{SYMBOL_DIAGNOSTICS_COUNT}: {}", kept.len())];
    if filtered {
        lines.push(SYMBOL_DIAGNOSTICS_FILTER.to_owned());
    }
    lines.extend(kept.iter().map(diagnostic_line));
    if omitted > 0 {
        lines.push(format!("{SYMBOL_OMITTED}: {omitted}"));
    }
    truncate_outcome(&lines.join("\n"), SYMBOL_MAX_OUTPUT_CHARS)
}

/// 진단 한 줄 표시. 위치·심각도·메시지를 붙임.
fn diagnostic_line(hit: &DiagnosticHit) -> String {
    format!(
        "{}:{}:{} [{}] {}",
        hit.line + 1,
        hit.start_column + 1,
        hit.end_column + 1,
        hit.severity,
        hit.message
    )
}
