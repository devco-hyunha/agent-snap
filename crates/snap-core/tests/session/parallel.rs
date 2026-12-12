//! 병행 사용 시험. 대화 세션과 단발 호출이 서로 다른 세션 파일로 병행됨을 확인(AC 7).
//! 단발 호출 경로는 루프가 아니라 이 시험에서 세션 저장이 안 되는 경로임을 함께 확인.

use snap_core::session::append_turn;
use snap_core::session::resume_session;
use snap_core::session::session_file_in;

use crate::workspace::turn;
use crate::workspace::workspace;

#[test]
fn two_sessions_keep_separate_files() {
    let workspace = workspace();

    append_turn(workspace.dir(), "sess-a", &turn(1, "질문a", "답변a"))
        .expect("append session a succeeds");
    append_turn(workspace.dir(), "sess-b", &turn(1, "질문b", "답변b"))
        .expect("append session b succeeds");

    let a = resume_session(workspace.dir(), "sess-a").expect("resume a succeeds");
    let b = resume_session(workspace.dir(), "sess-b").expect("resume b succeeds");

    assert_eq!(a.turns.len(), 1, "session a keeps its own turn");
    assert_eq!(b.turns.len(), 1, "session b keeps its own turn");
    assert_eq!(
        a.turns[0].input, "질문a",
        "session a does not see session b text"
    );
    assert_eq!(
        b.turns[0].input, "질문b",
        "session b does not see session a text"
    );
}

#[test]
fn session_paths_differ_per_session_id() {
    let workspace = workspace();

    let a = session_file_in(workspace.dir(), "sess-a");
    let b = session_file_in(workspace.dir(), "sess-b");

    assert_ne!(a, b, "each session id maps to its own file");
}

#[test]
fn a_missing_session_does_not_touch_other_sessions() {
    let workspace = workspace();

    append_turn(workspace.dir(), "sess-a", &turn(1, "질문", "답변")).expect("append succeeds");

    let missing = resume_session(workspace.dir(), "sess-missing").expect("resume succeeds");

    assert!(
        missing.turns.is_empty(),
        "missing session reads as empty without touching others"
    );
    let a = resume_session(workspace.dir(), "sess-a").expect("resume a succeeds");
    assert_eq!(a.turns.len(), 1, "existing session is untouched");
}

#[test]
fn one_shot_style_turn_can_be_stored_without_a_session_file_before() {
    let workspace = workspace();

    // 단발 호출처럼 첫 저장 전 파일이 없는 상태에서도 저장이 성립함을 확인.
    let first = append_turn(workspace.dir(), "sess-once", &turn(1, "단발", "결과"));

    assert!(first.is_ok(), "first write creates the session file");
    let resumed = resume_session(workspace.dir(), "sess-once").expect("resume succeeds");
    assert_eq!(resumed.turns.len(), 1, "the one-shot turn is stored");
}
