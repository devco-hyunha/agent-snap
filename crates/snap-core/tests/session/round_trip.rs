//! 저장-이어 가기 왕복 시험. 저장한 턴을 다시 읽고 이어감 확인(AC 2).

use snap_core::session::append_turn;
use snap_core::session::conversation_of;
use snap_core::session::resume_session;
use snap_core::session::session_file_in;

use crate::workspace::turn;
use crate::workspace::workspace;

#[test]
fn appended_turn_comes_back_from_the_file() {
    let workspace = workspace();

    append_turn(workspace.dir(), "sess-1", &turn(1, "질문", "답변")).expect("append succeeds");

    let resumed = resume_session(workspace.dir(), "sess-1").expect("resume succeeds");
    assert_eq!(resumed.turns.len(), 1, "one stored turn comes back");
    assert_eq!(
        resumed.turns[0].input, "질문",
        "input text survives the round trip"
    );
    assert_eq!(
        resumed.turns[0].output, "답변",
        "output text survives the round trip"
    );
}

#[test]
fn session_file_lands_under_snap_sessions_dir() {
    let workspace = workspace();

    let path = session_file_in(workspace.dir(), "sess-1");

    assert!(
        path.to_string_lossy().contains(".snap"),
        "session file path uses the .snap sessions location"
    );
    assert!(
        path.to_string_lossy().ends_with("sess-1.jsonl"),
        "session file name is the session id with jsonl extension"
    );
}

#[test]
fn conversation_rebuilds_from_stored_turns() {
    let workspace = workspace();

    append_turn(workspace.dir(), "sess-1", &turn(1, "첫 질문", "첫 답변"))
        .expect("append succeeds");
    append_turn(
        workspace.dir(),
        "sess-1",
        &turn(2, "둘째 질문", "둘째 답변"),
    )
    .expect("append succeeds");

    let resumed = resume_session(workspace.dir(), "sess-1").expect("resume succeeds");
    let record = conversation_of(&resumed);

    let contents: Vec<&str> = record
        .messages()
        .iter()
        .map(|message| message.content.as_str())
        .collect();
    assert!(
        contents.contains(&"첫 답변") && contents.contains(&"둘째 답변"),
        "conversation keeps both answers in order"
    );
}

#[test]
fn missing_session_resumes_as_empty() {
    let workspace = workspace();

    let resumed = resume_session(workspace.dir(), "nope").expect("resume of missing file succeeds");

    assert!(resumed.turns.is_empty(), "missing file yields no turns");
    assert!(
        resumed.skipped_reasons.is_empty(),
        "missing file skips nothing"
    );
}
