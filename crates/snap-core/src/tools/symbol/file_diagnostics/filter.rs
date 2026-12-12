//! 진단 심각도 필터. 최소 심각도 이상만 남기고 필터 적용 여부를 표시.

use crate::tools::symbol::types::DiagnosticHit;

/// 최소 심각도 이상 진단만 남김. 필터가 실제로 걸렀으면 참을 함께 돌려줌.
/// 심각도 숫자는 1(오류)~4(힌트)라 큰 숫자가 더 약한 신호.
#[must_use]
pub fn filter_diagnostics(
    diagnostics: &[DiagnosticHit],
    min_severity: u8,
) -> (Vec<DiagnosticHit>, bool) {
    let kept: Vec<DiagnosticHit> = diagnostics
        .iter()
        .filter(|hit| hit.severity >= min_severity)
        .cloned()
        .collect();
    let filtered = kept.len() != diagnostics.len();
    (kept, filtered)
}
