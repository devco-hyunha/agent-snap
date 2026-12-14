//! 요청 경계 변경 감지 시험. mtime+내용 해시 비교와 AC 3의
//! "파일 변경이 다음 요청 경계에서 반영"을 확인한다.

use std::fs;
use std::path::Path;
use std::time::SystemTime;

use snap_core::agent::instruction_index::detect_changes;
use snap_core::agent::instruction_index::scan_instructions;
use snap_core::agent::instruction_index::snapshot::Snapshot;
use snap_core::agent::instruction_index::types::ChangeKind;
use snap_core::agent::instruction_index::types::IndexChange;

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
fn unchanged_files_report_no_changes() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let root = temp.path();
    write_file(root, "AGENTS.md", "지시");

    let snapshot = Snapshot::from_scan(&scan_instructions(root));
    let changes = detect_changes(&snapshot, &scan_instructions(root));

    assert!(changes.is_empty(), "unchanged files report nothing");
}

#[test]
fn content_change_is_caught_even_when_timestamp_looks_same() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let root = temp.path();
    write_file(root, "AGENTS.md", "지시 원문");

    let snapshot = Snapshot::from_scan(&scan_instructions(root));
    // 같은 시각으로 다시 써도 내용 해시로 잡힌다(타임스탬프 세분도 사각지대 방지).
    write_file(root, "AGENTS.md", "지시 고친 문장");

    let changes = detect_changes(&snapshot, &scan_instructions(root));

    assert_eq!(
        changes,
        vec![IndexChange {
            path: root.join("AGENTS.md"),
            kind: ChangeKind::Modified,
        }],
        "a rewritten file is reported as modified at the next boundary"
    );
}

#[test]
fn rewritten_with_identical_content_reports_no_change() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let root = temp.path();
    write_file(root, "AGENTS.md", "같은 내용");

    let snapshot = Snapshot::from_scan(&scan_instructions(root));
    write_file(root, "AGENTS.md", "같은 내용");

    let changes = detect_changes(&snapshot, &scan_instructions(root));

    assert!(
        changes.is_empty(),
        "a rewrite with identical content is not a change (hash matches)"
    );
}

#[test]
fn added_and_removed_files_are_reported() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let root = temp.path();
    write_file(root, "AGENTS.md", "지시");

    let snapshot = Snapshot::from_scan(&scan_instructions(root));
    write_file(root, "rules/new.mdc", "새 규칙");
    fs::remove_file(root.join("AGENTS.md")).expect("test removes file");

    let changes = detect_changes(&snapshot, &scan_instructions(root));

    assert!(
        changes
            .iter()
            .any(|change| change.path.ends_with("new.mdc") && change.kind == ChangeKind::Added),
        "a new file is reported as added"
    );
    assert!(
        changes
            .iter()
            .any(|change| change.path.ends_with("AGENTS.md") && change.kind == ChangeKind::Removed),
        "a deleted file is reported as removed"
    );
}

#[test]
fn detection_does_not_mutate_the_snapshot_itself() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let root = temp.path();
    write_file(root, "AGENTS.md", "지시");

    let snapshot = Snapshot::from_scan(&scan_instructions(root));
    let before = snapshot.clone();
    write_file(root, "AGENTS.md", "고친 지시");
    let _ = detect_changes(&snapshot, &scan_instructions(root));

    assert_eq!(snapshot, before, "detection leaves the snapshot untouched");
}

#[test]
fn snapshot_records_size_time_and_hash_per_file() {
    let temp = tempfile::tempdir().expect("test creates temp folder");
    let root = temp.path();
    write_file(root, "AGENTS.md", "지시");

    let snapshot = Snapshot::from_scan(&scan_instructions(root));
    let row = snapshot
        .row_for(&root.join("AGENTS.md"))
        .expect("row exists for the scanned file");

    assert!(row.entry.bytes > 0, "size is recorded");
    assert!(
        row.entry.modified != SystemTime::UNIX_EPOCH,
        "modification time is recorded"
    );
    assert!(row.hash.is_some(), "content hash is recorded");
}
