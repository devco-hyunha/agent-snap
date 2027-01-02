//! 설정 홈 아래 프로젝트별 메모리 저장 경로 조립.
//! `<config_home>/projects/<fnv1a64_16hex>/memory` 경로로 프로젝트 지시 파일과 분리.

use std::path::Path;
use std::path::PathBuf;

use crate::consts::memory::MEMORY_DIR_NAME;
use crate::consts::memory::MEMORY_INDEX_FILE_NAME;

/// FNV-1a 64비트 초기 오프셋.
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;

/// FNV-1a 64비트 프라임.
const FNV_PRIME: u64 = 0x0100_0000_01b3;

/// 프로젝트별 메모리 폴더 경로(`<config_home>/projects/<hash16>/memory`).
#[must_use]
pub fn memory_dir_for_project(config_home: &Path, project_root: &Path) -> PathBuf {
    let canonical = project_root
        .canonicalize()
        .unwrap_or_else(|_| project_root.to_path_buf());
    let key = fnv1a_hex16(canonical.to_string_lossy().as_bytes());
    config_home.join("projects").join(key).join(MEMORY_DIR_NAME)
}

/// 메모리 색인 파일 경로(`<memory_dir>/MEMORY.md`).
#[must_use]
pub fn index_file_in(memory_dir: &Path) -> PathBuf {
    memory_dir.join(MEMORY_INDEX_FILE_NAME)
}

/// 상시 층 파일 경로(`<memory_dir>/standing.md`).
#[must_use]
pub fn standing_file_in(memory_dir: &Path) -> PathBuf {
    memory_dir.join("standing.md")
}

/// 바이트 슬라이스의 FNV-1a 64비트 16자리 16진수 해시 계산.
#[must_use]
fn fnv1a_hex16(bytes: &[u8]) -> String {
    let mut hash = FNV_OFFSET_BASIS;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    format!("{hash:016x}")
}
