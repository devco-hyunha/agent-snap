//! 1단계 스캔 시험. 지시 파일만 골라 경로·메타데이터 행을 모는지 확인한다.
//! 본문은 읽지 않고(3단계 점진 공개), 숨김 폴더와 후보 아닌 파일은 거른다.

use std::fs;
use std::path::Path;

use snap_core::agent::instruction_index::scan_instructions;

/// 임시 폴더 아래 파일을 씀. 중간 폴더가 없으면 함께 만듦.
#[allow(clippy::expect_used)]
fn write_file(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("test creates folders");
    }
    fs::write(&path, text).expect("test writes file");
}

#[test]
fn scan_collects_instruction_files_only() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let root = temp.path();
    write_file(root, "AGENTS.md", "지시");
    write_file(root, "rules/style.mdc", "규칙");
    write_file(root, "notes.txt", "메모");
    write_file(root, "src/lib.rs", "코드");

    let entries = scan_instructions(root);
    let names: Vec<String> = entries
        .iter()
        .map(|entry| {
            entry
                .path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .to_string()
        })
        .collect();

    assert!(
        names.contains(&"AGENTS.md".to_owned()),
        "root AGENTS.md is scanned"
    );
    assert!(
        names.contains(&"style.mdc".to_owned()),
        "mdc rule is scanned"
    );
    assert!(
        names.contains(&"notes.txt".to_owned()),
        "txt file is scanned"
    );
    assert!(
        !names.iter().any(|name| name == "lib.rs"),
        "non-instruction files are skipped"
    );
}

#[test]
fn scan_records_size_and_modified_metadata() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let root = temp.path();
    write_file(root, "AGENTS.md", "가나다");

    let entries = scan_instructions(root);
    let entry = entries
        .iter()
        .find(|entry| entry.path.ends_with("AGENTS.md"))
        .expect("AGENTS.md is found by scan");

    assert!(entry.bytes > 0, "file size is recorded");
    assert!(
        entry.modified != std::time::SystemTime::UNIX_EPOCH,
        "modification time is recorded"
    );
}

#[test]
fn scan_skips_hidden_folders() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let root = temp.path();
    write_file(root, "AGENTS.md", "지시");
    write_file(root, ".snap/sessions/AGENTS.md", "숨김 지시");

    let entries = scan_instructions(root);

    assert_eq!(
        entries.len(),
        1,
        "instruction files inside hidden folders are not scanned"
    );
}
