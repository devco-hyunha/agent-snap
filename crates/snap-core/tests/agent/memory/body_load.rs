//! 메모리 본문 온디맨드 읽기 시험.
//! 본문은 이름으로 하나를 골라 읽고, 없는 주제는 실패와 따로 보고한다.

use std::path::Path;

use snap_core::agent::memory::body::BodyRead;
use snap_core::agent::memory::body::load_body;
use snap_core::agent::memory::paths::index_file_in;
use snap_core::agent::memory::paths::memory_dir_for_project;

/// 색인 파일을 씀. 색인이 있어도 본문은 이름으로 따로 읽음을 보여 준다.
#[allow(clippy::expect_used)]
fn write_index(memory_dir: &Path, text: &str) {
    std::fs::create_dir_all(memory_dir).expect("test creates memory folder");
    std::fs::write(index_file_in(memory_dir), text).expect("test writes index file");
}

#[test]
fn body_is_read_only_when_asked_by_name() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let memory_dir = memory_dir_for_project(temp.path(), temp.path());
    write_index(&memory_dir, "색인 행");
    let _ = std::fs::write(memory_dir.join("빌드.md"), "빌드는 release로 한다");

    let read = load_body(&memory_dir, "빌드.md");

    match read {
        BodyRead::Present { text } => {
            assert_eq!(text, "빌드는 release로 한다", "the body is read on demand");
        }
        other => panic!("expected Present, got {other:?}"),
    }
}

#[test]
fn missing_body_is_reported_apart_from_failures() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let memory_dir = memory_dir_for_project(temp.path(), temp.path());

    assert_eq!(
        load_body(&memory_dir, "없음.md"),
        BodyRead::Missing,
        "a missing topic file reads as missing"
    );
}
