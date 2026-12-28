//! 커맨드 판정 시험. 입력 구분(일반·커맨드·오타)과 조회성 여부, 응답 중 판정 확인.

use snap_core::agent::chat::BusyVerdict;
use snap_core::agent::chat::ClassifiedInput;
use snap_core::agent::chat::CommandKind;
use snap_core::agent::chat::classify_input;
use snap_core::agent::chat::is_inquiry;
use snap_core::agent::chat::verdict_while_busy;

/// 오타 입력 하나.
#[allow(clippy::expect_used)]
fn unknown_input() -> ClassifiedInput {
    match classify_input("/nope") {
        ClassifiedInput::Unknown { name } => {
            assert_eq!(name, "nope", "the typo keeps its name");
            ClassifiedInput::Unknown {
                name: "nope".to_owned(),
            }
        }
        other => panic!("typo input is unknown, got {other:?}"),
    }
}

/// 커맨드 입력 하나.
fn command_input(kind: CommandKind) -> ClassifiedInput {
    let input = match kind {
        CommandKind::Models => "/models",
        CommandKind::Sessions => "/sessions",
        CommandKind::Session => "/session sess-a",
        CommandKind::Compact => "/compact",
        CommandKind::Help => "/help",
        CommandKind::Plan => "/plan",
    };
    #[allow(clippy::expect_used)]
    match classify_input(input) {
        ClassifiedInput::Command(command) => {
            assert_eq!(command.kind, kind, "the input parses to {kind:?}");
            ClassifiedInput::Command(command)
        }
        other => panic!("command input parses, got {other:?}"),
    }
}

#[test]
fn plain_text_is_user_text() {
    assert_eq!(
        classify_input("일반 질문"),
        ClassifiedInput::UserText,
        "text without a slash stays user input"
    );
    assert_eq!(
        classify_input("/"),
        ClassifiedInput::UserText,
        "a bare slash is not a command input"
    );
}

#[test]
fn slash_input_with_unknown_name_is_typo() {
    let typo = classify_input("/no-such-command");
    assert!(
        matches!(typo, ClassifiedInput::Unknown { .. }),
        "unknown slash input is a typo, got {typo:?}"
    );
}

#[test]
fn help_command_is_recognized() {
    assert_eq!(
        command_input(CommandKind::Help),
        ClassifiedInput::Command(snap_core::agent::chat::SlashCommand {
            kind: CommandKind::Help,
            argument: String::new(),
        })
    );
}

#[test]
fn only_lookup_commands_are_inquiries() {
    assert!(is_inquiry(&CommandKind::Models), "models is a lookup");
    assert!(is_inquiry(&CommandKind::Sessions), "sessions is a lookup");
    assert!(is_inquiry(&CommandKind::Help), "help is a lookup");
    assert!(
        !is_inquiry(&CommandKind::Session),
        "session switch changes the session, not a lookup"
    );
    assert!(
        !is_inquiry(&CommandKind::Compact),
        "compact changes context, not a lookup"
    );
}

#[test]
fn idle_input_has_no_busy_verdict() {
    assert_eq!(
        verdict_while_busy(false, &command_input(CommandKind::Models)),
        None,
        "an idle turn just runs normally"
    );
    assert_eq!(
        verdict_while_busy(false, &unknown_input()),
        None,
        "typos on an idle turn are not a busy concern"
    );
}

#[test]
fn busy_turn_runs_lookup_commands_immediately() {
    assert_eq!(
        verdict_while_busy(true, &command_input(CommandKind::Sessions)),
        Some(BusyVerdict::RunNow(snap_core::agent::chat::SlashCommand {
            kind: CommandKind::Sessions,
            argument: String::new(),
        })),
        "lookup commands run while busy"
    );
}

#[test]
fn busy_turn_queues_other_commands() {
    assert_eq!(
        verdict_while_busy(true, &command_input(CommandKind::Compact)),
        Some(BusyVerdict::Queue),
        "changing commands wait for the turn"
    );
    assert_eq!(
        verdict_while_busy(true, &command_input(CommandKind::Session)),
        Some(BusyVerdict::Queue),
        "session switch waits for the turn"
    );
}

#[test]
fn busy_turn_marks_typos_without_queueing() {
    assert_eq!(
        verdict_while_busy(true, &unknown_input()),
        Some(BusyVerdict::UnknownTypo),
        "typos are shown right away, not queued"
    );
    assert_eq!(
        verdict_while_busy(true, &ClassifiedInput::UserText),
        None,
        "plain text is not a command concern"
    );
}
