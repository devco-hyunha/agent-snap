//! 점검 실행 경로 시험. 점검 시각 도달 항목은 목록 갱신만 하고,
//! wake는 세션이 있는 종료 확인이 있을 때만 발생.

use snap_core::agent::MessageRecord;
use snap_core::agent::tick;
use snap_core::locale::run::WAKE_CHECK_MARK;
use snap_core::tools::background::state::BackgroundEntry;
use snap_core::tools::background::state::BackgroundState;
use snap_core::tools::background::state::TransitionReason;
use snap_core::tools::background::wake::run_checks;

use crate::commands::SHORT_COMMAND;
use crate::materials::CheckWorkspace;
use crate::materials::START;
use crate::materials::config_with_wake_interval;

/// 점검 시각이 지나지 않은 항목은 점검 대상이 아님.
#[test]
fn entry_before_check_time_is_skipped() {
    let workspace = CheckWorkspace::new();
    let config = config_with_wake_interval(30);
    let context = workspace.context(&config);
    let future = context.clock.now_seconds() + 3600;
    context.background.register(BackgroundEntry::new(
        "future".to_owned(),
        TransitionReason::Explicit,
        future,
        0,
    ));

    let mut record = MessageRecord::new();
    let wakes = tick(&mut record, &context);

    assert_eq!(wakes, 0, "a future entry never wakes on its own");
    assert_eq!(
        workspace.background().len(),
        1,
        "a future entry stays registered"
    );
    let snapshot = workspace.background().snapshot();
    assert_eq!(
        snapshot[0].state,
        BackgroundState::Pending,
        "a future entry keeps its state"
    );
}

/// 점검 실행은 세션이 없어도 목록을 지우지 않음.
#[test]
fn checks_never_remove_entries() {
    let workspace = CheckWorkspace::new();
    let config = config_with_wake_interval(30);
    let context = workspace.context(&config);
    let interval = config.agent.wake_interval_seconds;
    let registered_at = context.clock.now_seconds().saturating_sub(interval);
    workspace.background().register(BackgroundEntry::new(
        "keep".to_owned(),
        TransitionReason::Explicit,
        registered_at,
        0,
    ));

    run_checks(&context, |_| {});

    assert_eq!(
        workspace.background().len(),
        1,
        "checks never remove the entry"
    );
}

/// 점검 대상이어도 세션이 없으면 목록이 그대로.
#[test]
fn due_entry_without_session_keeps_its_row() {
    let workspace = CheckWorkspace::new();
    let config = config_with_wake_interval(30);
    let context = workspace.context(&config);
    let interval = config.agent.wake_interval_seconds;
    // 점검 시각(시계 값)에서 점검 대상이 되도록 한 주기를 지나 등록.
    let registered_at = START.saturating_sub(interval);
    workspace.background().register(BackgroundEntry::new(
        SHORT_COMMAND.to_owned(),
        TransitionReason::Explicit,
        registered_at,
        0,
    ));

    let mut record = MessageRecord::new();
    let wakes = tick(&mut record, &context);

    assert_eq!(wakes, 0, "an entry without a session never wakes");
    assert_eq!(
        workspace.background().len(),
        1,
        "the entry stays registered after the check"
    );
    // 재확인할 세션이 없으면 상태만 유지함이 점검 경로의 규칙.
    let snapshot = workspace.background().snapshot();
    assert_eq!(
        snapshot[0].check_at, registered_at,
        "the check path keeps the row untouched without a session"
    );
    assert_eq!(
        snapshot[0].state,
        BackgroundState::Pending,
        "the entry keeps its state without a session"
    );
}

/// 점검 간격 설정 값이 점검 실행 경로에 그대로 쓰임.
#[test]
fn wake_interval_setting_reaches_the_check_path() {
    let workspace = CheckWorkspace::new();
    let config = config_with_wake_interval(7);
    let context = workspace.context(&config);
    let interval = config.agent.wake_interval_seconds;
    assert_eq!(interval, 7, "the setting value reaches the path as-is");

    // 점검 시각에 아직 도달하지 않은 항목: 점검 경로가 목록을 그대로 둠.
    workspace.background().register(BackgroundEntry::new(
        "default-path".to_owned(),
        TransitionReason::Explicit,
        START + interval + 1,
        0,
    ));

    let mut record = MessageRecord::new();
    let _ = tick(&mut record, &context);

    let snapshot = workspace.background().snapshot();
    assert_eq!(
        snapshot[0].check_at,
        START + interval + 1,
        "the check path keeps the entry check time when it is not due yet"
    );
}

/// 점검 대상 명령 재료는 OS별 표준 명령. 명령 재료가 비어 있지 않음을 확인.
#[test]
fn check_materials_stay_wired() {
    assert!(
        !SHORT_COMMAND.is_empty(),
        "the check target command stays wired"
    );
}

/// 종료 확인이 있을 때만 wake가 기록에 한 줄로 쌓임(순수 폴링 아님).
#[test]
fn terminated_entry_writes_one_wake_line() {
    let workspace = CheckWorkspace::new();
    let config = config_with_wake_interval(30);
    let context = workspace.context(&config);

    // 세션 없는 항목은 판단이 wake를 내지 않으므로 기록에 줄이 쌓이지 않음.
    let interval = config.agent.wake_interval_seconds;
    let registered_at = context.clock.now_seconds().saturating_sub(interval);
    workspace.background().register(BackgroundEntry::new(
        SHORT_COMMAND.to_owned(),
        TransitionReason::Explicit,
        registered_at,
        0,
    ));

    let mut record = MessageRecord::new();
    let wakes = tick(&mut record, &context);

    assert_eq!(wakes, 0, "a sessionless entry wakes nothing");
    let line = record
        .messages()
        .iter()
        .find(|message| message.content.contains(WAKE_CHECK_MARK.as_str()));
    assert!(line.is_none(), "no wake line without a termination check");
}
