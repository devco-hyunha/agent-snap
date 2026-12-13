//! 메모리 저장 경로 조립. 프로젝트 설정 홈 아래 메모리 폴더(결정 73).
//! 지시 파일과 분리된 자리라 작업 폴더 경로로는 조립하지 않음.

use std::path::Path;
use std::path::PathBuf;

use crate::consts::memory::MEMORY_DIR_NAME;
use crate::consts::memory::MEMORY_INDEX_FILE_NAME;

/// 프로젝트별 메모리 폴더 경로. 설정 홈(`config::config_dir` 결과) 아래 `memory` 폴더.
#[must_use]
pub fn memory_dir_in(config_home: &Path) -> PathBuf {
    config_home.join(MEMORY_DIR_NAME)
}

/// 메모리 색인 파일 경로. `<memory_dir>/MEMORY.md`.
#[must_use]
pub fn index_file_in(memory_dir: &Path) -> PathBuf {
    memory_dir.join(MEMORY_INDEX_FILE_NAME)
}

/// 상시 층 파일 경로. `<memory_dir>/standing.md`.
#[must_use]
pub fn standing_file_in(memory_dir: &Path) -> PathBuf {
    memory_dir.join("standing.md")
}
