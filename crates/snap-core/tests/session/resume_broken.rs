//! 잘린 줄 건너뛰기 시험. 조립 실패 줄은 건너뛰고 이유를 밝힘.

use std::io::Write;

use snap_core::session::resume_session;

use crate::workspace;
use crate::workspace::turn;

/// 턴 하나를 json 문자열로 만듦.
#[allow(clippy::expect_used)]
fn turn_line(index: u64) -> String {
    serde_json::to_string(&turn(index, "질문", "답변")).expect("test turn serializes")
}

#[test]
fn broken_line_is_skipped_with_a_reason() {
    let workspace = workspace::workspace();
    let dir = workspace.dir();
    let path = snap_core::session::session_file_in(dir, "sess-1");
    std::fs::create_dir_all(path.parent().expect("parent exists")).expect("creates folder");
    let mut file = std::fs::File::create(&path).expect("test creates session file");
    writeln!(file, "{}", turn_line(1)).expect("writes first line");
    writeln!(file, r#"{{"index": 2, "trunc"#).expect("writes broken line");
    writeln!(file, "{}", turn_line(3)).expect("writes last line");

    let resumed = resume_session(dir, "sess-1").expect("resume succeeds despite broken line");

    assert_eq!(
        resumed.turns.len(),
        2,
        "good lines survive around the broken one"
    );
    assert_eq!(resumed.turns[0].index, 1, "first good line keeps its order");
    assert_eq!(resumed.turns[1].index, 3, "last good line keeps its order");
    assert_eq!(
        resumed.skipped_reasons.len(),
        1,
        "the broken line reports one skip reason"
    );
    assert!(
        !resumed.skipped_reasons[0].is_empty(),
        "the skip reason is not empty"
    );
}

#[test]
fn wrong_shape_line_is_skipped() {
    let workspace = workspace::workspace();
    let dir = workspace.dir();
    let path = snap_core::session::session_file_in(dir, "sess-1");
    std::fs::create_dir_all(path.parent().expect("parent exists")).expect("creates folder");
    let mut file = std::fs::File::create(&path).expect("test creates session file");
    writeln!(file, r#"{{"hello": "world"}}"#).expect("writes wrong-shape line");

    let resumed = resume_session(dir, "sess-1").expect("resume succeeds");

    assert!(resumed.turns.is_empty(), "wrong-shape line yields no turn");
    assert_eq!(
        resumed.skipped_reasons.len(),
        1,
        "wrong-shape line reports a skip reason"
    );
}

#[test]
fn empty_lines_are_ignored_silently() {
    let workspace = workspace::workspace();
    let dir = workspace.dir();
    let path = snap_core::session::session_file_in(dir, "sess-1");
    std::fs::create_dir_all(path.parent().expect("parent exists")).expect("creates folder");
    let mut file = std::fs::File::create(&path).expect("test creates session file");
    writeln!(file).expect("writes empty line");
    writeln!(file, "{}", turn_line(1)).expect("writes turn line");

    let resumed = resume_session(dir, "sess-1").expect("resume succeeds");

    assert_eq!(resumed.turns.len(), 1, "empty line does not break the turn");
    assert!(
        resumed.skipped_reasons.is_empty(),
        "empty line reports no skip reason"
    );
}
