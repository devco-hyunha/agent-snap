//! 세션 저널 저장·단조 seq·가림·크래시 복구 단위 시험.

use std::io::Write;

use snap_core::context::JournalInput;
use snap_core::context::JournalKind;
use snap_core::context::JournalStore;
use snap_core::context::JsonlJournalStore;
use snap_core::context::journal::journal_file_in;
use tempfile::tempdir;

#[test]
fn journal_appends_monotonic_seq_and_redacts_secrets() {
    let dir = tempdir().unwrap();
    let store = JsonlJournalStore::for_session(dir.path(), "sess-1");
    let first = store
        .append(JournalInput {
            turn: 1,
            kind: JournalKind::Prompt,
            key: None,
            resolved: false,
            body: "use key sk-1234567890abcdef123456".to_owned(),
        })
        .unwrap();
    let second = store
        .append(JournalInput {
            turn: 2,
            kind: JournalKind::Edit,
            key: Some("src/main.rs".to_owned()),
            resolved: false,
            body: "edited main.rs".to_owned(),
        })
        .unwrap();
    assert_eq!(first.seq, 1);
    assert_eq!(second.seq, 2);
    assert!(!first.body.contains("sk-1234567890abcdef123456"));
    let loaded = store.load_all().unwrap();
    assert_eq!(loaded.len(), 2);
    assert_eq!(store.get_by_seq(2).unwrap().unwrap().body, "edited main.rs");
}

#[test]
fn journal_skips_corrupted_last_line_on_crash_recovery() {
    let dir = tempdir().unwrap();
    let store = JsonlJournalStore::for_session(dir.path(), "sess-crash");
    store
        .append(JournalInput {
            turn: 1,
            kind: JournalKind::Decision,
            key: None,
            resolved: false,
            body: "keep jsonl".to_owned(),
        })
        .unwrap();
    let path = journal_file_in(dir.path(), "sess-crash");
    let mut file = std::fs::OpenOptions::new().append(true).open(path).unwrap();
    writeln!(file, "{{\"seq\":2,\"broken\":").unwrap();
    let rows = store.load_all().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].seq, 1);
}
