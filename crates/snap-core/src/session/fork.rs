//! 기존 세션의 턴 기록을 복사해 새 세션으로 분기(복제)하는 저장 로직.

use std::path::Path;

use crate::session::archive_ops::is_safe_session_id;
use crate::session::id::new_session_id;
use crate::session::store::SessionStoreError;
use crate::session::store::read_session_name;
use crate::session::store::session_file_in;
use crate::session::store::write_session_name;

/// 기존 세션의 턴 기록을 복사해 새 세션으로 분기. `max_turns`가 있으면 앞 N턴만 복사.
pub fn fork_session(
    working_dir: &Path,
    source_id: &str,
    max_turns: Option<usize>,
) -> Result<Option<String>, SessionStoreError> {
    if !is_safe_session_id(source_id) {
        return Ok(None);
    }
    let source_path = session_file_in(working_dir, source_id);
    if !source_path.is_file() {
        return Ok(None);
    }
    let content = std::fs::read_to_string(&source_path)?;
    let lines: Vec<&str> = content.lines().filter(|l| !l.trim().is_empty()).collect();
    let slice = match max_turns {
        Some(limit) if limit < lines.len() => &lines[..limit],
        _ => &lines[..],
    };
    let new_id = new_session_id();
    let target_path = session_file_in(working_dir, &new_id);
    if let Some(parent) = target_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let joined = if slice.is_empty() {
        String::new()
    } else {
        format!("{}\n", slice.join("\n"))
    };
    std::fs::write(&target_path, joined)?;
    if let Some(name) = read_session_name(working_dir, source_id) {
        let _ = write_session_name(working_dir, &new_id, &format!("{name} (fork)"));
    }
    Ok(Some(new_id))
}
