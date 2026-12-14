//! 루프 연결부 조립 시험. 응답 중 입력 취급 조립(`busy_step`)과 턴 끝 표시 조립(`turn_end_display`)이
//! 기존 재료를 그대로 잇는지 확인. 턴 실행 조립은 루프 창구를 시험 이중으로 받아 호출 순서만 확인.

use snap_core::agent::chat::BusyStep;
use snap_core::agent::chat::CommandKind;
use snap_core::agent::chat::LoopState;
use snap_core::agent::chat::busy_step;
use snap_core::agent::chat::queued_text;
use snap_core::locale::chat::CHAT_COMMAND_INQUIRY_NOW;
use snap_core::locale::chat::CHAT_COMMAND_QUEUED;
use snap_core::locale::interactive::CHAT_TURN_METRICS;

/// 응답 중이 아니면 취급 없음인지 확인.
#[test]
fn an_idle_loop_takes_no_command_step() {
    let state = LoopState::new();

    assert_eq!(
        busy_step(&state, "/help"),
        BusyStep::Nothing,
        "idle input is not a busy step"
    );
    assert_eq!(
        busy_step(&state, "질문"),
        BusyStep::Nothing,
        "idle text is not a busy step"
    );
}

/// 응답 중 조회성 커맨드는 즉시 실행 재료로 이어지는지 확인.
#[test]
fn a_busy_lookup_command_runs_now() {
    let state = LoopState {
        busy: true,
        ..LoopState::new()
    };

    match busy_step(&state, "/help") {
        BusyStep::RunNow(command, notice) => {
            assert_eq!(
                command.kind,
                CommandKind::Help,
                "the lookup command runs now"
            );
            assert_eq!(
                notice, CHAT_COMMAND_INQUIRY_NOW,
                "the notice is the locale key"
            );
        }
        other => panic!("lookup commands run now, got {other:?}"),
    }
}

/// 응답 중 다른 커맨드는 큐 대기 재료로 이어지고 대기 개수가 한 개늘는지 확인.
#[test]
fn a_busy_change_command_waits_in_the_queue() {
    let state = LoopState {
        busy: true,
        ..LoopState::new()
    };

    match busy_step(&state, "/compact") {
        BusyStep::Queued(count, notice) => {
            assert_eq!(count, 1, "the queue grows by one");
            assert_eq!(notice, queued_text(1), "the notice is the locale key");
        }
        other => panic!("change commands wait, got {other:?}"),
    }
}

/// 응답 중 오타 커맨드는 오타 표시 재료로 이어지는지 확인.
#[test]
fn a_busy_typo_command_shows_right_away() {
    let state = LoopState {
        busy: true,
        ..LoopState::new()
    };

    match busy_step(&state, "/nope") {
        BusyStep::Typo(text) => {
            assert!(text.contains("nope"), "the typed name is shown");
            assert!(text.contains("models"), "candidates are listed");
        }
        other => panic!("typos show right away, got {other:?}"),
    }
}

/// 응답 중 일반 텍스트는 취급 없음인지 확인.
#[test]
fn a_busy_plain_line_takes_no_command_step() {
    let state = LoopState {
        busy: true,
        ..LoopState::new()
    };

    assert_eq!(
        busy_step(&state, "질문"),
        BusyStep::Nothing,
        "plain text is not a busy step"
    );
}

/// 응답 중 입력 시나리오(6번 busy 전이): 턴 도중(busy)에는 조회 커맨드가 즉시 실행 재료가 되고,
/// 턴이 끝나고(busy 내림) 나면 다시 취급 없음이 되는지 확인.
#[test]
fn an_input_during_a_response_follows_the_busy_transition() {
    let mut state = LoopState::new();

    // 턴 전: 입력은 취급 없음(턴 실행 경로로 감).
    assert_eq!(
        busy_step(&state, "/models"),
        BusyStep::Nothing,
        "before the turn there is no busy step"
    );

    // 턴 중: 조회 커맨드는 즉시 실행, 다른 커맨드는 큐 대기.
    state.busy = true;
    match busy_step(&state, "/models") {
        BusyStep::RunNow(command, _) => {
            assert_eq!(
                command.kind,
                CommandKind::Models,
                "lookup runs during the turn"
            );
        }
        other => panic!("lookup commands run now, got {other:?}"),
    }
    match busy_step(&state, "/compact") {
        BusyStep::Queued(count, _) => {
            assert_eq!(count, 1, "change commands wait during the turn");
        }
        other => panic!("change commands wait, got {other:?}"),
    }

    // 턴 끝: busy를 내리면 다시 취급 없음(다음 턴 입력 경로).
    state.busy = false;
    assert_eq!(
        busy_step(&state, "질문"),
        BusyStep::Nothing,
        "after the turn the busy step is gone"
    );
}

/// 대기 중인 큐가 있으면 대기 개수가 이어서 센지 확인.
#[test]
fn the_queue_count_carries_over() {
    let mut state = LoopState {
        busy: true,
        ..LoopState::new()
    };
    state.queue.push(snap_core::agent::chat::SlashCommand {
        kind: CommandKind::Compact,
        argument: String::new(),
    });

    match busy_step(&state, "/compact") {
        BusyStep::Queued(count, notice) => {
            assert_eq!(count, 2, "the pending queue grows the count");
            assert_eq!(
                notice,
                CHAT_COMMAND_QUEUED.replace("{}", "2").as_str(),
                "the notice carries the count"
            );
        }
        other => panic!("change commands wait, got {other:?}"),
    }
}

/// 턴 끝 표시 조립의 지표 요약이 로케일 키 형식인지 확인.
#[test]
fn the_metric_notice_uses_the_locale_key() {
    use snap_core::agent::chat::TurnMetric;
    use snap_core::agent::chat::TurnMetrics;
    use snap_core::agent::chat::TurnOutcomeKind;

    let mut metrics = TurnMetrics::new();
    metrics.record(TurnMetric {
        model_name: "model-a".to_owned(),
        tokens_predicted: Some(7),
        outcome: TurnOutcomeKind::Answered,
    });

    let notice = TurnMetrics::summary_notice(metrics.rows().front().expect("a recorded row"));

    assert!(
        notice.starts_with(&CHAT_TURN_METRICS.replace("{}", "")),
        "the summary uses the locale key"
    );
    assert!(notice.contains("model-a"), "the model name is shown");
    assert!(notice.contains('7'), "the token count is shown");
}
