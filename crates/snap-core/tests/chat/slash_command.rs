//! 슬래시 커맨드 해석 시험. 세 종류 커맨드 인식과 일반 입력 구분 확인.

use snap_core::agent::chat::CommandKind;
use snap_core::agent::chat::parse_slash_command;

#[test]
fn models_command_is_recognized() {
    let parsed = parse_slash_command("/models").expect("models command parses");

    assert_eq!(parsed.kind, CommandKind::Models);
    assert!(parsed.argument.is_empty(), "models has no argument");
}

#[test]
fn sessions_command_is_recognized() {
    let parsed = parse_slash_command("/sessions").expect("sessions command parses");

    assert_eq!(parsed.kind, CommandKind::Sessions);
}

#[test]
fn session_command_carries_the_id_argument() {
    let parsed = parse_slash_command("/session sess-a").expect("session command parses");

    assert_eq!(parsed.kind, CommandKind::Session);
    assert_eq!(parsed.argument, "sess-a", "argument keeps the id");
}

#[test]
fn surrounding_spaces_are_trimmed() {
    let parsed = parse_slash_command("  /session   sess-a  ").expect("padded command parses");

    assert_eq!(parsed.kind, CommandKind::Session);
    assert_eq!(parsed.argument, "sess-a", "argument is trimmed");
}

#[test]
fn plain_text_is_not_a_command() {
    assert!(
        parse_slash_command("일반 질문").is_none(),
        "plain text stays as user input"
    );
    assert!(
        parse_slash_command("models").is_none(),
        "missing slash is not a command"
    );
}

#[test]
fn compact_command_is_recognized() {
    let parsed = parse_slash_command("/compact").expect("compact command parses");

    assert_eq!(parsed.kind, CommandKind::Compact);
    assert!(parsed.argument.is_empty(), "compact has no argument");
}

#[test]
fn compact_command_carries_the_focus_argument() {
    let parsed = parse_slash_command("/compact 미완 작업 위주로").expect("compact parses");

    assert_eq!(parsed.kind, CommandKind::Compact);
    assert_eq!(
        parsed.argument, "미완 작업 위주로",
        "argument keeps the focus instructions"
    );
}

#[test]
fn unknown_command_is_not_recognized() {
    assert!(
        parse_slash_command("/no-such-command").is_none(),
        "unknown command is not recognized"
    );
    assert!(
        parse_slash_command("/").is_none(),
        "bare slash is not a command"
    );
}
