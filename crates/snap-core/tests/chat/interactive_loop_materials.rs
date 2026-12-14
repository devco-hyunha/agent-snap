//! 루프 재료 조립 시험. 입력 판정→커맨드 판정→지표의 재료 조립이 기존 재료를 그대로 잇는지 확인.

use snap_core::agent::chat::BusyHandling;
use snap_core::agent::chat::BusyVerdict;
use snap_core::agent::chat::ClassifiedInput;
use snap_core::agent::chat::CommandKind;
use snap_core::agent::chat::InputVerdict;
use snap_core::agent::chat::SlashCommand;
use snap_core::agent::chat::classify_input;
use snap_core::agent::chat::classify_line;
use snap_core::agent::chat::handling_of;
use snap_core::agent::chat::queued_text;
use snap_core::agent::chat::verdict_while_busy;
use snap_core::locale::chat::CHAT_COMMAND_INQUIRY_NOW;

/// 빈 입력은 종료를 가르는지 확인.
#[test]
fn an_empty_line_ends_the_loop() {
    assert_eq!(classify_line(""), InputVerdict::End, "empty line ends");
    assert_eq!(classify_line("   "), InputVerdict::End, "spaces end too");
}

/// 종료 커맨드는 슬래시 해석과 따로 가르는지 확인.
#[test]
fn exit_commands_are_cut_before_slash_parsing() {
    assert_eq!(classify_line("/exit"), InputVerdict::End, "/exit ends");
    assert_eq!(classify_line("/quit"), InputVerdict::End, "/quit ends");
    assert_eq!(
        classify_line(" /exit "),
        InputVerdict::End,
        "padded exit ends"
    );
}

/// 접두 있는 다른 입력은 슬래시 판정으로 넘기는지 확인.
#[test]
fn other_slash_inputs_go_to_command_parsing() {
    assert_eq!(
        classify_line("/nope"),
        InputVerdict::Slash,
        "typo slash input goes to slash parsing"
    );
    assert_eq!(
        classify_line("/models"),
        InputVerdict::Slash,
        "known slash input goes to slash parsing"
    );
}

/// 접두 없는 입력은 사용자 텍스트로 남는지 확인.
#[test]
fn plain_lines_stay_user_text() {
    assert_eq!(
        classify_line("안녕"),
        InputVerdict::UserText,
        "plain text stays"
    );
    assert_eq!(
        classify_line("hello"),
        InputVerdict::UserText,
        "plain english stays"
    );
}

/// 응답 중 조회성 커맨드는 즉시 실행 재료로 이어지는지 확인.
#[test]
fn inquiry_command_becomes_run_now_material() {
    let verdict = verdict_while_busy(true, &classify_input("/help"));

    assert_eq!(
        verdict,
        Some(BusyVerdict::RunNow(SlashCommand {
            kind: CommandKind::Help,
            argument: String::new(),
        }))
    );
    let handling = handling_of(verdict.expect("inquiry verdict"), 0, "");

    match handling {
        BusyHandling::RunNow(command, notice) => {
            assert_eq!(command.kind, CommandKind::Help, "the command runs now");
            assert_eq!(
                notice, CHAT_COMMAND_INQUIRY_NOW,
                "the notice is the locale key"
            );
        }
        other => panic!("lookup commands run now, got {other:?}"),
    }
}

/// 응답 중 다른 커맨드는 큐 대기 재료로 이어지는지 확인.
#[test]
fn changing_command_becomes_queue_material() {
    let verdict = verdict_while_busy(
        true,
        &ClassifiedInput::Command(SlashCommand {
            kind: CommandKind::Compact,
            argument: String::new(),
        }),
    );

    let handling = handling_of(verdict.expect("queue verdict"), 2, "");

    assert_eq!(
        handling,
        BusyHandling::Queued(2, queued_text(2)),
        "queue handling carries the wait count and locale text"
    );
}

/// 응답 중 오타는 오타 표시 재료로 이어지는지 확인.
#[test]
fn typo_becomes_typo_material() {
    let handling = handling_of(BusyVerdict::UnknownTypo, 0, "nope");

    match handling {
        BusyHandling::Typo(text) => {
            assert!(text.contains("nope"), "the typed name is shown");
            assert!(text.contains("models"), "candidates are listed");
        }
        other => panic!("typos show right away, got {other:?}"),
    }
}
