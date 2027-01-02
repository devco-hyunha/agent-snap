//! 세션 턴 되돌리기. 마지막 턴 또는 지정 1-based 턴부터 끝까지 원자적으로 제거.

use std::path::Path;

use crate::jsonc::write_text_atomic;
use crate::session::record::StoredTurn;
use crate::session::store::session_file_in;

/// 세션 파일에서 마지막 유효 턴 한 줄을 원자적으로 제거하고 그 턴을 반환.
/// 파일이 없거나 턴이 비어 있으면 `None`.
#[must_use]
pub fn pop_last_turn(working_dir: &Path, session_id: &str) -> Option<StoredTurn> {
    let path = session_file_in(working_dir, session_id);
    let raw = std::fs::read_to_string(&path).ok()?;
    let mut lines: Vec<&str> = raw.lines().filter(|l| !l.trim().is_empty()).collect();
    while let Some(last) = lines.pop() {
        if let Ok(turn) = serde_json::from_str::<StoredTurn>(last) {
            let mut next = lines.join("\n");
            if !next.is_empty() {
                next.push('\n');
            }
            write_text_atomic(&path, &next).ok()?;
            return Some(turn);
        }
    }
    None
}

/// 세션 파일에서 1-based `turn_index` 턴부터 끝까지 원자적으로 제거하고 해당 턴을 반환.
#[must_use]
pub fn rewind_to_turn(
    working_dir: &Path,
    session_id: &str,
    turn_index: usize,
) -> Option<StoredTurn> {
    if turn_index == 0 {
        return None;
    }
    let path = session_file_in(working_dir, session_id);
    let raw = std::fs::read_to_string(&path).ok()?;
    let mut kept: Vec<&str> = Vec::new();
    let mut valid_count = 0usize;
    let mut target: Option<StoredTurn> = None;
    for line in raw.lines().filter(|l| !l.trim().is_empty()) {
        if let Ok(turn) = serde_json::from_str::<StoredTurn>(line) {
            valid_count += 1;
            if valid_count == turn_index {
                target = Some(turn);
                break;
            }
        }
        kept.push(line);
    }
    let removed = target?;
    let mut next = kept.join("\n");
    if !next.is_empty() {
        next.push('\n');
    }
    write_text_atomic(&path, &next).ok()?;
    Some(removed)
}
