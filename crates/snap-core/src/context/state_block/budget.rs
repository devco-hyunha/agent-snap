//! `<snap_state>` 바이트 예산 내 `ratio = score * 0.7^k / bytes` 줄 선택.

use std::collections::BTreeMap;

use crate::consts::context::STATE_SECTION_DIMINISH;
use crate::context::state_block::types::StateSection;

/// 후보 풀에서 바이트 예산 안에 드는 줄을 점수 효율 순으로 선택.
#[must_use]
pub fn pick_within_budget(
    mut pool: Vec<(StateSection, String, f64, u64)>,
    mut remaining: usize,
) -> BTreeMap<StateSection, Vec<String>> {
    let mut counts: BTreeMap<StateSection, i32> = BTreeMap::new();
    let mut chosen: BTreeMap<StateSection, Vec<String>> = BTreeMap::new();
    while !pool.is_empty() && remaining > 0 {
        let mut best_idx: Option<usize> = None;
        let mut best_key: Option<(f64, u64)> = None;
        for (idx, (section, text, score, seq)) in pool.iter().enumerate() {
            let line_len = section.label().len() + 2 + text.len() + 1;
            if line_len > remaining {
                continue;
            }
            let k = *counts.get(section).unwrap_or(&0);
            let ratio = score * STATE_SECTION_DIMINISH.powi(k) / (line_len as f64);
            let is_better = match best_key {
                None => true,
                Some((b_ratio, b_seq)) => {
                    ratio > b_ratio || ((ratio - b_ratio).abs() < f64::EPSILON && *seq > b_seq)
                }
            };
            if is_better {
                best_idx = Some(idx);
                best_key = Some((ratio, *seq));
            }
        }
        let Some(idx) = best_idx else {
            break;
        };
        let (section, text, _, _) = pool.swap_remove(idx);
        let line = format!("{}: {text}\n", section.label());
        remaining = remaining.saturating_sub(line.len());
        *counts.entry(section).or_insert(0) += 1;
        chosen.entry(section).or_default().push(line);
    }
    chosen
}
