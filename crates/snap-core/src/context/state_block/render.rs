//! `<snap_state>` 2048B 예산·포인터 치환 결정론적 렌더러.

use crate::consts::context::STATE_BLOCK_BUDGET_BYTES;
use crate::consts::context::STATE_POINTER_THRESHOLD_BYTES;
use crate::context::journal::JournalRow;
use crate::context::state_block::budget::pick_within_budget;
use crate::context::state_block::select::select_candidates;
use crate::context::state_block::types::ScoredCandidate;
use crate::context::state_block::types::StateSection;

/// 저널 행을 2048B 예산 안의 결정론적 `<snap_state>` 블록으로 렌더.
#[must_use]
pub fn render_state_block(session_id: &str, rows: &[JournalRow], current_turn: u32) -> String {
    let upto = rows.iter().map(|r| r.seq).max().unwrap_or(0);
    let header = format!("<snap_state session=\"{session_id}\" upto=\"{upto}\">\n");
    let footer = "more: ctx_search(query)\n</snap_state>";
    let candidates = select_candidates(rows, current_turn);
    let mut remaining = STATE_BLOCK_BUDGET_BYTES.saturating_sub(header.len() + footer.len());
    let mut now_line = String::new();
    let mut pool = Vec::new();
    for cand in candidates {
        if cand.section == StateSection::LastRequest {
            let line = format!("<now: {}>\n", format_entry(&cand));
            if line.len() <= remaining {
                remaining -= line.len();
                now_line = line;
            }
        } else {
            pool.push((cand.section, format_entry(&cand), cand.score, cand.row.seq));
        }
    }
    let chosen = pick_within_budget(pool, remaining);
    let mut out = String::with_capacity(STATE_BLOCK_BUDGET_BYTES);
    out.push_str(&header);
    out.push_str(&now_line);
    for section in StateSection::BODY_ORDER {
        if let Some(lines) = chosen.get(&section) {
            for line in lines {
                out.push_str(line);
            }
        }
    }
    out.push_str(footer);
    out
}

/// 640B 초과 본문은 중간 절단 없이 포인터로 치환.
fn format_entry(cand: &ScoredCandidate) -> String {
    let single = cand
        .row
        .body
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if single.len() > STATE_POINTER_THRESHOLD_BYTES {
        return format!(
            "#{} ({}B) ctx_resume(seq:{})",
            cand.row.seq,
            cand.row.body.len(),
            cand.row.seq
        );
    }
    format!("#{} {}", cand.row.seq, single)
}
