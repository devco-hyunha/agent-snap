//! 임시 상태 문서 읽기·쓰기 및 지시 파일 색인 런타임 경계 동기화 단위 시험.

use snap_core::context::InstructionIndexBoard;
use snap_core::session::SessionState;
use snap_core::session::read_state;
use snap_core::session::write_state;
use tempfile::tempdir;

#[test]
fn state_doc_writes_and_reads_redacted_content() {
    let dir = tempdir().unwrap();
    assert!(read_state(dir.path()).is_none());
    let state = SessionState {
        model_name: "local-qwen".to_owned(),
        context_window: 65536,
        summary: "압축 완료, 비밀 sk-1234567890abcdef123456 제외".to_owned(),
        constraints: vec!["반드시 테스트 통과".to_owned()],
    };
    write_state(dir.path(), &state).unwrap();
    let loaded = read_state(dir.path()).unwrap();
    assert!(loaded.contains("local-qwen"));
    assert!(!loaded.contains("sk-1234567890abcdef123456"));
}

#[test]
fn instruction_index_board_detects_changes_toggles_and_reinjects() {
    let dir = tempdir().unwrap();
    let agents_md = dir.path().join("AGENTS.md");
    std::fs::write(&agents_md, "# 규칙 v1\n").unwrap();
    let board = InstructionIndexBoard::new();
    let first = board.sync_boundary(dir.path(), "s1", true);
    assert!(first.enabled);
    assert!(!first.reinject_needed);
    assert!(first.index_text.is_some());

    std::fs::write(&agents_md, "# 규칙 v2 변경됨\n").unwrap();
    let second = board.sync_boundary(dir.path(), "s1", false);
    assert!(second.reinject_needed);
    assert!(!second.changes.is_empty());

    board.set_override("s1", Some(false));
    let disabled = board.sync_boundary(dir.path(), "s1", true);
    assert!(!disabled.enabled);
    assert!(disabled.index_text.is_none());
}
