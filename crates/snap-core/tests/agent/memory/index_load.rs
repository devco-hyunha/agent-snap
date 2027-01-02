//! 색인 매번 로드와 상한 적용 시험.
//! 색인은 매번 올라가고, 상한을 넘는 부분은 버린다.

use std::path::Path;

use snap_core::agent::memory::index::IndexLoad;
use snap_core::agent::memory::index::load_index;
use snap_core::agent::memory::limits::IndexLimit;
use snap_core::agent::memory::limits::apply_limit;
use snap_core::agent::memory::paths::index_file_in;
use snap_core::agent::memory::paths::memory_dir_for_project;
use snap_core::consts::memory::MEMORY_INDEX_MAX_BYTES;

/// 메모리 폴더 아래 색인 파일을 씀. 메모리 폴더 자체가 없으면 함께 만듦.
#[allow(clippy::expect_used)]
fn write_index(memory_dir: &Path, text: &str) {
    std::fs::create_dir_all(memory_dir).expect("test creates memory folder");
    std::fs::write(index_file_in(memory_dir), text).expect("test writes index file");
}

#[test]
fn index_loads_every_time_and_keeps_the_whole_text_within_limit() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let memory_dir = memory_dir_for_project(temp.path(), temp.path());
    write_index(&memory_dir, "- 주제: 빌드 규칙");

    let first = load_index(&memory_dir);
    let second = load_index(&memory_dir);

    assert_eq!(first, second, "loading twice yields the same index");
    match first {
        IndexLoad::Present { text, limit } => {
            assert_eq!(text, "- 주제: 빌드 규칙", "text is kept verbatim");
            assert_eq!(limit, IndexLimit::WithinLimit, "no overflow reported");
        }
        other => panic!("expected Present, got {other:?}"),
    }
}

#[test]
fn index_over_limit_drops_the_excess_and_reports_it() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let memory_dir = memory_dir_for_project(temp.path(), temp.path());
    let body = "가".repeat(MEMORY_INDEX_MAX_BYTES + 512);
    write_index(&memory_dir, &body);

    let loaded = load_index(&memory_dir);

    match &loaded {
        IndexLoad::Present { text, limit } => {
            assert!(
                text.len() <= MEMORY_INDEX_MAX_BYTES,
                "the excess past the limit is dropped on load"
            );
            assert_eq!(*limit, apply_limit(body.len()), "the overflow is reported");
        }
        other => panic!("expected Present, got {other:?}"),
    }
    assert!(
        loaded.over_limit_notice().is_some(),
        "an over-limit index carries a notice"
    );
}

#[test]
fn missing_index_is_reported_apart_from_failures() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let memory_dir = memory_dir_for_project(temp.path(), temp.path());

    assert_eq!(
        load_index(&memory_dir),
        IndexLoad::Missing,
        "no index file reads as missing"
    );
}
