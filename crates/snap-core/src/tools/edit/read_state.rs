//! `read_file` 호출 시점 파일 `mtime` 기록과 `edit_file` 외부 변경 충돌 감지.

use std::collections::HashMap;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::OnceLock;
use std::time::SystemTime;

/// 마지막으로 읽은 파일의 수정 시각 캐시.
static READ_MTIMES: OnceLock<Mutex<HashMap<PathBuf, SystemTime>>> = OnceLock::new();

fn store() -> &'static Mutex<HashMap<PathBuf, SystemTime>> {
    READ_MTIMES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// `read_file`·`edit_file` 성공 시 현재 파일의 `mtime` 기록.
pub(crate) fn record_file_read(path: &Path) {
    let Ok(meta) = std::fs::metadata(path) else {
        return;
    };
    let Ok(mtime) = meta.modified() else {
        return;
    };
    let key = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    if let Ok(mut guard) = store().lock() {
        guard.insert(key, mtime);
    }
}

/// 이전에 읽은 파일이 외부에서 수정돼 `mtime`이 달라졌는지 검사.
pub(crate) fn is_externally_modified(path: &Path) -> bool {
    let key = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let recorded = store()
        .lock()
        .ok()
        .and_then(|guard| guard.get(&key).copied());
    let Some(recorded) = recorded else {
        return false;
    };
    let Ok(current) = std::fs::metadata(path).and_then(|m| m.modified()) else {
        return false;
    };
    current != recorded
}
