//! `AttemptState`·`ConstraintRegistry` 세션 단위 JSON 영속 저장·복원.

use std::path::Path;
use std::path::PathBuf;

use crate::agent::chat::compact::types::PersistedCompactState;
use crate::session::session_dir_in;

/// 세션 압축 상태 파일 경로(`<project>/.snap/sessions/<session_id>.compact.json`).
#[must_use]
pub fn compact_state_file_in(working_dir: &Path, session_id: &str) -> PathBuf {
    session_dir_in(working_dir).join(format!("{session_id}.compact.json"))
}

/// 저장된 압축 상태 로드. 없거나 손상되면 기본값 반환.
#[must_use]
pub fn load_compact_state(working_dir: &Path, session_id: &str) -> PersistedCompactState {
    let path = compact_state_file_in(working_dir, session_id);
    std::fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

/// 압축 상태를 세션 파일에 저장.
pub fn save_compact_state(
    working_dir: &Path,
    session_id: &str,
    state: &PersistedCompactState,
) -> std::io::Result<()> {
    let path = compact_state_file_in(working_dir, session_id);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let body = serde_json::to_string_pretty(state)
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
    std::fs::write(path, body)
}
