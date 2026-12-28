//! hunk 묶기. 바뀐 줄을 중심으로 문맥 줄을 붙여 hunk 단위로 모으고 머리를 짓는다.

use crate::consts::server::DIFF_CONTEXT_LINES;
use crate::server::diff::types::DiffHunkView;
use crate::server::diff::types::DiffLineKind;
use crate::server::diff::types::DiffLineView;

/// 바뀐 줄을 중심으로 문맥 줄을 붙여 hunk로 묶고 머리를 짓는다.
pub fn group_hunks(lines: &[DiffLineView]) -> Vec<DiffHunkView> {
    let changed: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.kind != DiffLineKind::Context)
        .map(|(index, _)| index)
        .collect();
    let mut hunks = Vec::new();
    let mut start = 0;
    let mut end = 0;
    let mut open = false;
    for &index in &changed {
        let from = index.saturating_sub(DIFF_CONTEXT_LINES);
        let to = (index + DIFF_CONTEXT_LINES + 1).min(lines.len());
        if !open || from > end {
            if open {
                hunks.push(make_hunk(lines, start, end));
            }
            start = from;
            end = to;
            open = true;
        } else {
            end = end.max(to);
        }
    }
    if open {
        hunks.push(make_hunk(lines, start, end));
    }
    hunks
}

/// 구간 [start, end)의 줄들로 hunk 하나와 머리를 만든다.
fn make_hunk(lines: &[DiffLineView], start: usize, end: usize) -> DiffHunkView {
    let slice = &lines[start..end];
    let old_start = slice.iter().find_map(|line| line.old_number).unwrap_or(0);
    let new_start = slice.iter().find_map(|line| line.new_number).unwrap_or(0);
    let old_count = slice
        .iter()
        .filter(|line| line.old_number.is_some())
        .count();
    let new_count = slice
        .iter()
        .filter(|line| line.new_number.is_some())
        .count();
    DiffHunkView {
        header: format!("@@ -{old_start},{old_count} +{new_start},{new_count} @@"),
        lines: slice.to_vec(),
    }
}
