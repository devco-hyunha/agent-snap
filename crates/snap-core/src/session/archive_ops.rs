//! 아카이브 세션 조회 및 복원 저장 로직.

use std::path::Path;

use crate::consts::session::SESSION_FILE_EXT;
use crate::session::archive_types::ArchivedSessionInfo;
use crate::session::store::SessionStoreError;
use crate::session::store::session_archive_dir;
use crate::session::store::session_dir_in;
use crate::session::store::session_file_in;
use crate::session::store::session_meta_in;

/// 세션 식별자가 경로 순회·드라이브 접두(`:`)·제어 문자 없는 안전한 영숫자/`-`/`_`인지 검증.
#[must_use]
pub(crate) fn is_safe_session_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// 아카이브 폴더의 세션 목록을 최신순으로 반환.
#[must_use]
pub fn list_archived_sessions(working_dir: &Path) -> Vec<ArchivedSessionInfo> {
    let dir = session_archive_dir(working_dir);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let suffix = format!(".{SESSION_FILE_EXT}");
    let mut items = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(fname) = name.to_str() else { continue };
        let Some(id) = fname.strip_suffix(&suffix) else {
            continue;
        };
        if id.ends_with(".audit") || !is_safe_session_id(id) {
            continue;
        }
        let meta_path = dir.join(format!("{id}.meta.json"));
        let label = std::fs::read_to_string(meta_path)
            .ok()
            .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
            .and_then(|v| v.get("name").and_then(|n| n.as_str()).map(str::to_owned))
            .filter(|s| !s.is_empty());
        items.push(ArchivedSessionInfo {
            id: id.to_owned(),
            name: label,
        });
    }
    items.sort_by(|a, b| b.id.cmp(&a.id));
    items
}

/// 아카이브된 세션을 활성 세션 폴더로 복원.
pub fn restore_archived_session(
    working_dir: &Path,
    session_id: &str,
) -> Result<bool, SessionStoreError> {
    if !is_safe_session_id(session_id) {
        return Ok(false);
    }
    let archive_dir = session_archive_dir(working_dir);
    let archived_jsonl = archive_dir.join(format!("{session_id}.{SESSION_FILE_EXT}"));
    if !archived_jsonl.is_file() {
        return Ok(false);
    }
    std::fs::create_dir_all(session_dir_in(working_dir))?;
    std::fs::rename(&archived_jsonl, session_file_in(working_dir, session_id))?;
    let archived_meta = archive_dir.join(format!("{session_id}.meta.json"));
    if archived_meta.is_file() {
        std::fs::rename(&archived_meta, session_meta_in(working_dir, session_id))?;
    }
    Ok(true)
}
