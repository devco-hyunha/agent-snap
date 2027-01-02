//! MMR(`0.7/0.3`) 재순위 및 2048B 예산 기반 저널 검색.

use std::collections::HashSet;

use crate::consts::context::MMR_REDUNDANCY_WEIGHT;
use crate::consts::context::MMR_RELEVANCE_WEIGHT;
use crate::consts::context::RECALL_BUDGET_BYTES;
use crate::consts::context::RECALL_MIN_SCORE;
use crate::context::journal::JournalRow;
use crate::context::recall::bm25::score_bm25;
use crate::context::recall::types::RecallHit;
use crate::context::recall::types::TokenizedDoc;

/// BM25 + MMR(`0.7/0.3`)로 최소 점수(5.0) 이상·2048B 예산 내 행 선별.
#[must_use]
pub fn search_journal(rows: &[JournalRow], query: &str) -> Vec<RecallHit> {
    let mut pool: Vec<(TokenizedDoc<'_>, f64)> = score_bm25(rows, query)
        .into_iter()
        .filter(|(_, score)| *score >= RECALL_MIN_SCORE)
        .collect();
    if pool.is_empty() {
        return Vec::new();
    }
    let max_score = pool.iter().map(|(_, s)| *s).fold(1.0_f64, f64::max);
    let mut selected_sets: Vec<HashSet<String>> = Vec::new();
    let mut results = Vec::new();
    let mut remaining = RECALL_BUDGET_BYTES;
    while !pool.is_empty() && remaining > 0 {
        let mut best_idx: Option<usize> = None;
        let mut best_mmr = f64::NEG_INFINITY;
        for (idx, (doc, score)) in pool.iter().enumerate() {
            let line_bytes = formatted_len(doc.row);
            if line_bytes > remaining {
                continue;
            }
            let rel = *score / max_score;
            let overlap = max_overlap(&doc.unique, &selected_sets);
            let mmr = MMR_RELEVANCE_WEIGHT * rel - MMR_REDUNDANCY_WEIGHT * overlap;
            if mmr > best_mmr {
                best_mmr = mmr;
                best_idx = Some(idx);
            }
        }
        let Some(idx) = best_idx else {
            break;
        };
        let (doc, score) = pool.swap_remove(idx);
        remaining = remaining.saturating_sub(formatted_len(doc.row));
        selected_sets.push(doc.unique);
        results.push(RecallHit {
            row: doc.row.clone(),
            score,
        });
    }
    results
}

/// 기존 선택 문서들과의 최대 자카드 유사도 계산.
fn max_overlap(candidate: &HashSet<String>, chosen: &[HashSet<String>]) -> f64 {
    if candidate.is_empty() || chosen.is_empty() {
        return 0.0;
    }
    chosen
        .iter()
        .map(|set| {
            let inter = candidate.intersection(set).count() as f64;
            let union = candidate.union(set).count().max(1) as f64;
            inter / union
        })
        .fold(0.0_f64, f64::max)
}

/// 출력 한 줄의 바이트 길이 추정(중간 절단 금지 판정용).
fn formatted_len(row: &JournalRow) -> usize {
    format!("#{} (turn {}): {}\n", row.seq, row.turn, row.body).len()
}
