//! 프로젝트별 메모리 저장 경로와 파일 이름 고정 시험.

use std::path::Path;

use snap_core::agent::memory::paths::index_file_in;
use snap_core::agent::memory::paths::memory_dir_for_project;
use snap_core::agent::memory::paths::standing_file_in;
use snap_core::consts::memory::MEMORY_DIR_NAME;
use snap_core::consts::memory::MEMORY_INDEX_FILE_NAME;

#[test]
fn memory_dir_sits_under_config_home_per_project_hash() {
    let dir_a = memory_dir_for_project(Path::new("C:/config-home"), Path::new("C:/proj-a"));
    let dir_b = memory_dir_for_project(Path::new("C:/config-home"), Path::new("C:/proj-b"));

    assert!(dir_a.starts_with(Path::new("C:/config-home").join("projects")));
    assert_eq!(
        dir_a.file_name().and_then(|n| n.to_str()),
        Some(MEMORY_DIR_NAME)
    );
    assert_ne!(dir_a, dir_b);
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
