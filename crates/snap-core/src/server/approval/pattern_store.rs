//! 영속 승인 패턴 저장/조회/삭제 정본.
//! 사용자 설정 폴더(`config_dir`)에 원자 저장하며 비밀 조각 재검증과 잠금을 보장.

use std::collections::BTreeSet;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::OnceLock;

use crate::consts::rules::APPROVAL_PATTERNS_FILE_NAME;
use crate::consts::session::SNAP_DIR_NAME;
use crate::jsonc::write_text_atomic;
use crate::server::approval::body::is_safe_approval_pattern;

static STORE_LOCK: OnceLock<Mutex<Option<(PathBuf, PathBuf)>>> = OnceLock::new();

fn store_lock() -> &'static Mutex<Option<(PathBuf, PathBuf)>> {
    STORE_LOCK.get_or_init(|| Mutex::new(None))
}

/// 영속 패턴 저장 경로(설정 폴더·프로젝트 폴더) 등록 후 기존 패턴 목록 로드.
pub fn init_pattern_store(config_dir: &Path, project_dir: &Path) -> Vec<String> {
    let Ok(mut guard) = store_lock().lock() else {
        return Vec::new();
    };
    *guard = Some((config_dir.to_path_buf(), project_dir.to_path_buf()));
    read_validated_patterns(config_dir, project_dir)
}

/// 저장된 안전 검증 통과 승인 패턴 목록 조회(사용자 설정 폴더 우선, 구 경로 읽기 폴백).
#[must_use]
pub fn load_persisted_patterns(config_dir: &Path, project_dir: &Path) -> Vec<String> {
    let Ok(_guard) = store_lock().lock() else {
        return Vec::new();
    };
    read_validated_patterns(config_dir, project_dir)
}

/// 안전 검증을 통과한 패턴 한 건을 설정 폴더 파일에 원자 저장.
pub fn persist_pattern(description: &str) {
    if !is_safe_approval_pattern(description) {
        return;
    }
    let Ok(guard) = store_lock().lock() else {
        return;
    };
    let Some((config_dir, project_dir)) = guard.as_ref() else {
        return;
    };
    let mut set: BTreeSet<String> = read_validated_patterns(config_dir, project_dir)
        .into_iter()
        .collect();
    if set.insert(description.to_owned()) {
        let sorted: Vec<String> = set.into_iter().collect();
        let _ = write_patterns_atomic(config_dir, &sorted);
    }
}

/// 지정 인덱스의 영속 승인 패턴을 삭제하고 남은 안전 검증 목록을 원자 저장 후 반환.
pub fn delete_persisted_pattern(
    config_dir: &Path,
    project_dir: &Path,
    index: usize,
) -> Option<Vec<String>> {
    let Ok(_guard) = store_lock().lock() else {
        return None;
    };
    let mut list = read_validated_patterns(config_dir, project_dir);
    if index >= list.len() {
        return None;
    }
    list.remove(index);
    write_patterns_atomic(config_dir, &list).ok()?;
    Some(list)
}

fn read_validated_patterns(config_dir: &Path, project_dir: &Path) -> Vec<String> {
    let primary = config_dir.join(APPROVAL_PATTERNS_FILE_NAME);
    let legacy = project_dir
        .join(SNAP_DIR_NAME)
        .join(APPROVAL_PATTERNS_FILE_NAME);
    let path = if primary.exists() { primary } else { legacy };
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut set: BTreeSet<String> = serde_json::from_str::<Vec<String>>(&raw)
        .unwrap_or_default()
        .into_iter()
        .filter(|p| is_safe_approval_pattern(p))
        .collect();
    set.retain(|p| !p.trim().is_empty());
    set.into_iter().collect()
}

fn write_patterns_atomic(config_dir: &Path, patterns: &[String]) -> Result<(), String> {
    let _ = std::fs::create_dir_all(config_dir);
    let path = config_dir.join(APPROVAL_PATTERNS_FILE_NAME);
    let json = serde_json::to_string_pretty(patterns).map_err(|e| e.to_string())?;
    write_text_atomic(&path, &json).map_err(|e| e.to_string())
}
