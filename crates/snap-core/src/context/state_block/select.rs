//! `<snap_state>` 6섹션 후보 선별 및 해소·편집 합산.

use std::collections::BTreeMap;
use std::collections::HashMap;

use crate::context::journal::JournalKind;
use crate::context::journal::JournalRow;
use crate::context::state_block::cap::cap_candidates;
use crate::context::state_block::score::compute_score;
use crate::context::state_block::types::ScoredCandidate;
use crate::context::state_block::types::StateSection;

/// 저널 행을 6섹션 후보로 선별하고 상한 적용.
#[must_use]
pub fn select_candidates(rows: &[JournalRow], current_turn: u32) -> Vec<ScoredCandidate> {
    let last_prompt_seq = rows
        .iter()
        .filter(|r| r.kind == JournalKind::Prompt)
        .map(|r| r.seq)
        .max();
    let resolved_seq = resolved_map(rows);
    let mut edits: BTreeMap<&str, (&JournalRow, u32)> = BTreeMap::new();
    let mut buckets: BTreeMap<StateSection, Vec<ScoredCandidate>> = BTreeMap::new();
    for row in rows {
        classify_row(
            row,
            last_prompt_seq,
            &resolved_seq,
            &mut edits,
            &mut buckets,
            current_turn,
        );
    }
    for (row, repeat) in edits.into_values() {
        push_scored(
            &mut buckets,
            StateSection::ChangedFiles,
            row,
            current_turn,
            repeat,
        );
    }
    cap_candidates(buckets)
}

/// 키별 최신 해소 순번 맵 생성.
fn resolved_map(rows: &[JournalRow]) -> HashMap<&str, u64> {
    let mut map = HashMap::new();
    for row in rows.iter().filter(|r| r.resolved) {
        if let Some(key) = row.key.as_deref() {
            let entry = map.entry(key).or_insert(0);
            *entry = (*entry).max(row.seq);
        }
    }
    map
}

/// 단일 저널 행을 해당 섹션 버킷 또는 편집 집계에 분류.
fn classify_row<'a>(
    row: &'a JournalRow,
    last_prompt_seq: Option<u64>,
    resolved_seq: &HashMap<&str, u64>,
    edits: &mut BTreeMap<&'a str, (&'a JournalRow, u32)>,
    buckets: &mut BTreeMap<StateSection, Vec<ScoredCandidate>>,
    current_turn: u32,
) {
    match row.kind {
        JournalKind::Prompt => {
            let sec = if Some(row.seq) == last_prompt_seq {
                StateSection::LastRequest
            } else {
                StateSection::EarlierRequests
            };
            push_scored(buckets, sec, row, current_turn, 1);
        }
        JournalKind::ToolError => {
            let Some(key) = row.key.as_deref().filter(|k| !k.is_empty()) else {
                return;
            };
            if !row.resolved && !resolved_seq.get(key).is_some_and(|&s| s > row.seq) {
                push_scored(buckets, StateSection::OpenErrors, row, current_turn, 1);
            }
        }
        JournalKind::Edit => {
            if let Some(path) = row.key.as_deref().filter(|k| !k.is_empty()) {
                edits
                    .entry(path)
                    .and_modify(|(last, count)| {
                        *last = row;
                        *count = count.saturating_add(1);
                    })
                    .or_insert((row, 1));
            }
        }
        JournalKind::Decision => {
            push_scored(buckets, StateSection::Decisions, row, current_turn, 1)
        }
        JournalKind::Index => {
            push_scored(buckets, StateSection::IndexedSources, row, current_turn, 1)
        }
    }
}

/// 단일 후보 점수를 계산해 버킷에 추가.
fn push_scored(
    buckets: &mut BTreeMap<StateSection, Vec<ScoredCandidate>>,
    section: StateSection,
    row: &JournalRow,
    current_turn: u32,
    repeat: u32,
) {
    let age = current_turn.saturating_sub(row.turn);
    let score = compute_score(row.kind, age, repeat);
    buckets.entry(section).or_default().push(ScoredCandidate {
        section,
        row: row.clone(),
        repeat,
        score,
    });
}
