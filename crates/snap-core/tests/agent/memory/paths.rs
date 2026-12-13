//! 메모리 저장 경로와 파일 이름 고정 시험.

use std::path::Path;

use snap_core::agent::memory::paths::index_file_in;
use snap_core::agent::memory::paths::memory_dir_in;
use snap_core::agent::memory::paths::standing_file_in;
use snap_core::consts::memory::MEMORY_DIR_NAME;
use snap_core::consts::memory::MEMORY_INDEX_FILE_NAME;

#[test]
fn memory_dir_sits_under_the_config_home() {
    let dir = memory_dir_in(Path::new("C:/config-home"));

    assert_eq!(
        dir,
        Path::new("C:/config-home").join(MEMORY_DIR_NAME),
        "memory folder is separated from the instruction file location (decision 73)"
    );
}

#[test]
fn index_and_standing_file_names_are_fixed() {
    let dir = Path::new("memory");

    assert_eq!(
        index_file_in(dir).file_name().unwrap().to_str(),
        Some(MEMORY_INDEX_FILE_NAME),
        "index file name is the fixed MEMORY.md"
    );
    assert_eq!(
        standing_file_in(dir).file_name().unwrap().to_str(),
        Some("standing.md"),
        "standing layer file name is fixed"
    );
}
