//! `<snap_state>` 섹션당 85건·전체 340건 후보 상한 적용.

use std::collections::BTreeMap;

use crate::consts::context::SECTION_CANDIDATE_CAP;
use crate::consts::context::TOTAL_CANDIDATE_CAP;
use crate::context::state_block::types::ScoredCandidate;
use crate::context::state_block::types::StateSection;

/// 섹션당 85건·전체 340건 상한 적용(`last_request` 고정 보존).
#[must_use]
pub fn cap_candidates(
    mut buckets: BTreeMap<StateSection, Vec<ScoredCandidate>>,
) -> Vec<ScoredCandidate> {
    let pinned = buckets
        .remove(&StateSection::LastRequest)
        .unwrap_or_default();
    let mut others = Vec::new();
    for (_, mut list) in buckets {
        list.sort_by_key(|c| c.row.seq);
        if list.len() > SECTION_CANDIDATE_CAP {
            let drain = list.len() - SECTION_CANDIDATE_CAP;
            list.drain(..drain);
        }
        others.extend(list);
    }
    others.sort_by_key(|c| c.row.seq);
    let max_others = TOTAL_CANDIDATE_CAP.saturating_sub(pinned.len());
    if others.len() > max_others {
        let drain = others.len() - max_others;
        others.drain(..drain);
    }
    let mut all = pinned;
    all.extend(others);
    all
}
