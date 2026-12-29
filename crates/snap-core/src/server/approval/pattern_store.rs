//! 영속 승인 패턴 파일 저장/조회(`Deny > Ask > Allow` 우선순위는 `AsyncRuleApprover`가 보장).

use std::collections::HashSet;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::OnceLock;

use crate::consts::session::SNAP_DIR_NAME;

const PATTERNS_FILE_NAME: &str = "approval-patterns.json";
static STORE_DIR: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();

fn store_dir() -> &'static Mutex<Option<PathBuf>> {
    STORE_DIR.get_or_init(|| Mutex::new(None))
}

/// 영속 패턴 저장 기준 프로젝트 폴더를 등록하고 기존 패턴을 메모리로 불러옴.
pub fn init_pattern_store(project_dir: &Path) -> Vec<String> {
    if let Ok(mut guard) = store_dir().lock() {
        *guard = Some(project_dir.to_path_buf());
    }
    load_persisted_patterns(project_dir)
}

/// 디스크에 저장된 허용 패턴 목록을 읽고 안전 검증을 다시 통과한 항목만 반환.
#[must_use]
pub fn load_persisted_patterns(project_dir: &Path) -> Vec<String> {
    let path = project_dir.join(SNAP_DIR_NAME).join(PATTERNS_FILE_NAME);
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<String>>(&raw)
        .unwrap_or_default()
        .into_iter()
        .filter(|p| crate::server::approval::body::is_safe_approval_pattern(p))
        .collect()
}

/// 허용 패턴 한 건을 프로젝트 `.snap/approval-patterns.json`에 추가 영속 저장.
pub fn persist_pattern(description: &str) {
    let dir = store_dir().lock().ok().and_then(|g| g.clone());
    let Some(project_dir) = dir else {
        return;
    };
    let snap_dir = project_dir.join(SNAP_DIR_NAME);
    let _ = std::fs::create_dir_all(&snap_dir);
    let path = snap_dir.join(PATTERNS_FILE_NAME);
    let mut set: HashSet<String> = load_persisted_patterns(&project_dir).into_iter().collect();
    if set.insert(description.to_owned()) {
        let mut sorted: Vec<String> = set.into_iter().collect();
        sorted.sort();
        if let Ok(json) = serde_json::to_string_pretty(&sorted) {
            let _ = std::fs::write(path, json);
        }
    }
}
