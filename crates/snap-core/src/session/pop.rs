//! 세션 마지막 턴 되돌리기. jsonl 파일 끝 턴 한 줄을 원자적으로 제거해 돌려줌.

use std::path::Path;

use crate::jsonc::write_text_atomic;
use crate::session::record::StoredTurn;
use crate::session::store::session_file_in;

/// 세션 파일에서 마지막 유효 턴 한 줄을 원자적으로 제거하고 그 턴을 반환함.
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
