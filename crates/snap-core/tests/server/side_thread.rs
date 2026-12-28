//! 사이드 스레드 격리 시험. 별도 파일 저장·조회와 세션 목록 제외를 확인한다.

use snap_core::server::side::append_side_message;
use snap_core::server::side::read_side_messages;
use snap_core::server::side::side_file_in;
use snap_core::server::side::types::SideMessage;
use snap_core::session::create_session_file;
use snap_core::session::list_sessions;

use crate::workspace::workspace;

const SESSION: &str = "s1";

/// 격리: 사이드 메시지는 `<세션 ID>-side.jsonl` 별도 파일에만 쌓인다.
#[test]
fn side_messages_live_in_separate_file() {
    let ws = workspace();
    append_message(&ws, SESSION, "user", "곁길 질문");

    let side = side_file_in(ws.dir(), SESSION);
    assert!(side.is_file());
    assert!(
        side.file_name()
            .expect("file name")
            .to_string_lossy()
            .ends_with("-side.jsonl")
    );
}

/// 격리: 저장한 사이드 메시지는 순서대로 다시 읽힌다.
#[test]
fn side_messages_read_back_in_order() {
    let ws = workspace();
    append_message(&ws, SESSION, "user", "첫째 질문");
    append_message(&ws, SESSION, "assistant", "첫째 답");
    append_message(&ws, SESSION, "user", "둘째 질문");

    let messages = read_side_messages(ws.dir(), SESSION);
    let roles: Vec<&str> = messages.iter().map(|m| m.role.as_str()).collect();
    assert_eq!(roles, ["user", "assistant", "user"]);
    assert_eq!(messages[2].content, "둘째 질문");
}

/// 격리: 사이드 파일은 세션 목록에 잡히지 않는다.
#[test]
fn side_file_stays_out_of_session_list() {
    let ws = workspace();
    create_session_file(ws.dir(), SESSION).expect("create session");
    append_message(&ws, SESSION, "user", "곁길 질문");

    let ids = list_sessions(ws.dir());
    assert_eq!(ids, vec![SESSION.to_owned()]);
}

/// 사이드 메시지 한 건을 저장함.
#[allow(clippy::expect_used)]
fn append_message(ws: &crate::workspace::Workspace, session: &str, role: &str, text: &str) {
    let message = SideMessage {
        role: role.to_owned(),
        content: text.to_owned(),
        at: 1_700_000_000,
    };
    append_side_message(ws.dir(), session, &message).expect("append side message");
}
