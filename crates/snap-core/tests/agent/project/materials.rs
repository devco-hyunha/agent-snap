//! AGENTS.md 읽기·기록 시험이 함께 쓰는 작업 폴더 재료. 임시 작업 폴더 만들기와 바이트 쓰기만 둠.

use std::path::Path;
use std::path::PathBuf;

/// AGENTS.md를 읽을 임시 작업 폴더를 만듦. 드롭으로 지워질 임시 폴더 값과 함께 묶음.
#[allow(clippy::expect_used)]
pub(crate) fn working_folder() -> (tempfile::TempDir, PathBuf) {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let dir = temp.path().join("working");
    std::fs::create_dir_all(&dir).expect("test creates working folder");
    (temp, dir)
}

/// 작업 폴더 안 경로에 바이트를 씀. 부모 폴더가 없으면 함께 만듦.
#[allow(clippy::expect_used)]
pub(crate) fn write_bytes(dir: &Path, name: &str, bytes: &[u8]) {
    let path = dir.join(name);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("test creates parent folder");
    }
    std::fs::write(&path, bytes).expect("test writes file bytes");
}
