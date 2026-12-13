//! 3단계 본문 온디맨드 로드 시험. 색인이 가리킨 파일 하나만 골라 읽는다.

use std::fs;
use std::path::Path;

use snap_core::agent::instruction_index::body::load_body;
use snap_core::agent::memory::body::BodyRead;

/// 임시 폴더 아래 파일을 씀.
#[allow(clippy::expect_used)]
fn write_file(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("test creates folders");
    }
    fs::write(&path, text).expect("test writes file");
}

#[test]
fn body_is_read_only_when_asked_by_path() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let root = temp.path();
    write_file(root, "rules/style.mdc", "스타일 규칙");

    let read = load_body(&root.join("rules/style.mdc"));

    match read {
        BodyRead::Present { text } => {
            assert_eq!(text, "스타일 규칙", "the body is read on demand");
        }
        other => panic!("expected Present, got {other:?}"),
    }
}

#[test]
fn missing_body_is_reported_apart_from_failures() {
    let temp = tempfile::tempdir().expect("test creates temp folder");

    assert_eq!(
        load_body(&temp.path().join("없음.mdc")),
        BodyRead::Missing,
        "a missing body file reads as missing"
    );
}
