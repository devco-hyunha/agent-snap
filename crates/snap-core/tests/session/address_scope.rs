//! 지목 접근 범위 시험. 지정한 프로젝트 폴더 아래 세션만 허용, 그 밖은 거부 확인.

use snap_core::session::AddressError;
use snap_core::session::address_session;
use snap_core::session::append_turn;
use snap_core::session::check_project_dir;
use snap_core::session::list_sessions;
use snap_core::session::session_file_in;

use crate::workspace::turn;
use crate::workspace::workspace;

#[test]
fn existing_session_id_is_addressed() {
    let workspace = workspace();
    append_turn(workspace.dir(), "sess-a", &turn(1, "질문", "답변")).expect("append succeeds");

    let result = address_session(workspace.dir(), "sess-a").expect("existing id is addressed");

    assert_eq!(result.session_id, "sess-a");
}

#[test]
fn missing_id_is_not_found_and_asks_for_a_choice() {
    let workspace = workspace();

    let result = address_session(workspace.dir(), "no-such");

    assert!(matches!(result, Err(AddressError::NotFound)));
}

#[test]
fn traversal_outside_the_project_is_refused() {
    let workspace = workspace();

    let result = address_session(workspace.dir(), "../other/sess");

    assert!(
        matches!(result, Err(AddressError::OutOfScope)),
        "path escaping the sessions folder is refused"
    );
}

#[test]
fn session_in_another_project_folder_is_not_visible() {
    let other = workspace();
    append_turn(other.dir(), "sess-x", &turn(1, "질문", "답변")).expect("append succeeds");
    let current = workspace();

    let result = address_session(current.dir(), "sess-x");

    assert!(
        matches!(result, Err(AddressError::NotFound)),
        "another project's session is not addressable here"
    );
}

#[test]
fn listing_only_reads_own_project_sessions() {
    let workspace = workspace();
    append_turn(workspace.dir(), "sess-a", &turn(1, "질문", "답변")).expect("append succeeds");
    append_turn(workspace.dir(), "sess-b", &turn(1, "질문", "답변")).expect("append succeeds");

    let ids = list_sessions(workspace.dir());

    assert_eq!(
        ids,
        vec!["sess-a", "sess-b"],
        "own sessions are listed in order"
    );
}

#[test]
fn listing_ignores_files_that_are_not_sessions() {
    let workspace = workspace();
    let path = session_file_in(workspace.dir(), "sess-a");
    std::fs::create_dir_all(path.parent().expect("session file has a parent")).expect("mkdir");
    std::fs::write(
        path.parent().expect("parent").join("notes.txt"),
        "기타 파일",
    )
    .expect("write");

    let ids = list_sessions(workspace.dir());

    assert!(ids.is_empty(), "non-jsonl files are not sessions");
}

#[test]
fn listing_excludes_audit_files() {
    let workspace = workspace();
    append_turn(workspace.dir(), "sess-a", &turn(1, "질문", "답변")).expect("append succeeds");
    let audit_path =
        session_file_in(workspace.dir(), "sess-a").with_file_name("sess-a.audit.jsonl");
    std::fs::write(&audit_path, "{\"step\":\"tool\"}\n").expect("write audit file");

    let ids = list_sessions(workspace.dir());

    assert_eq!(
        ids,
        vec!["sess-a"],
        "audit files are not listed as sessions"
    );
}

#[test]
fn missing_sessions_folder_lists_nothing() {
    let workspace = workspace();

    let ids = list_sessions(workspace.dir());

    assert!(ids.is_empty(), "missing folder is an empty list");
}

#[test]
fn project_folder_without_sessions_is_refused() {
    let workspace = workspace();

    let result = check_project_dir(workspace.dir());

    assert!(
        matches!(result, Err(AddressError::OutOfScope)),
        "folder without sessions storage is refused"
    );
}
