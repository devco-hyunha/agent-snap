//! 압축 이력 재조립·창 한도 맞추기. 요약·보존 제약·꼬리 턴으로 턴 목록을 줄임.

use crate::consts::compact::COMPACT_TAIL_MESSAGES;
use crate::session::estimate_prompt_tokens;

/// 요약과 보존 제약, 창 안에 드는 최근 꼬리 턴으로 압축 이력을 재조립함.
pub(super) fn rebuild_turns(
    original: &[(String, String)],
    constraints: &[String],
    summary: &str,
    hard_window: u64,
) -> Vec<(String, String)> {
    let mut summary_block = summary.to_owned();
    if !constraints.is_empty() {
        summary_block = format!("{}\n{summary_block}", constraints.join("\n"));
    }
    let mut out = vec![(String::new(), summary_block)];
    let tail_keep = COMPACT_TAIL_MESSAGES.min(original.len());
    let tail_start = original.len().saturating_sub(tail_keep);
    let mut kept_tail: Vec<(String, String)> = Vec::new();
    for turn in original[tail_start..].iter().rev() {
        let mut candidate = out.clone();
        candidate.extend(kept_tail.iter().rev().cloned());
        candidate.push(turn.clone());
        if turns_tokens(&candidate) > hard_window {
            break;
        }
        kept_tail.push(turn.clone());
    }
    kept_tail.reverse();
    out.extend(kept_tail);
    fit_turns_to_window(out, hard_window)
}

/// 총 추정 토큰이 창 한도를 넘지 않도록 오래된 턴부터 덜어냄.
pub(super) fn fit_turns_to_window(
    mut turns: Vec<(String, String)>,
    hard_window: u64,
) -> Vec<(String, String)> {
    while turns.len() > 1 && turns_tokens(&turns) > hard_window {
        turns.remove(0);
    }
    turns
}

/// 턴 목록의 추정 입력 토큰 합.
fn turns_tokens(turns: &[(String, String)]) -> u64 {
    let texts: Vec<&str> = turns
        .iter()
        .flat_map(|(input, output)| [input.as_str(), output.as_str()])
        .collect();
    estimate_prompt_tokens(&texts)
}
