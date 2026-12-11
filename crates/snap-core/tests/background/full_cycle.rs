//! 점검 전 구간 시험. 가짜 시간으로 「도달→판단→wake」 전 구간을 확인.
//! 항목은 제품 등록 경로(실행 기한 만료 → 백그라운드 전환)로 세션 있는 항목을 만들고,
//! 점검 시각만 가짜 시간(`advance_to`)으로 옮김.

use std::thread;
use std::time::Duration;

use snap_core::agent::MessageRecord;
use snap_core::agent::tick;
use snap_core::consts::background::BACKGROUND_KEY;
use snap_core::locale::run::WAKE_CHECK_MARK;
use snap_core::tools::Tool;
use snap_core::tools::ToolOutcome;
use snap_core::tools::background::clock::Clock;
use snap_core::tools::background::state::BackgroundState;

use crate::commands::LONG_COMMAND;
use crate::materials::CheckWorkspace;
use crate::materials::config_for_full_cycle;

/// 점검 시각 도달 전에는 확인하지 않고, 도달 후 「판정→wake」까지 한 번에 이어지는지.
///
/// 등록은 제품 경로와 같음: 기한(1초)을 넘긴 명령은 만료 전환으로 세션 있는 항목이 되고,
/// 점검 시각은 고정 시계(등록 시각 + 주기)에 정해짐. 가짜 시간을 너머로 옮기면
/// 점검 경로가 세션을 재확인하고 종료 결과 한 줄을 기록에 쌓음.
#[tokio::test]
async fn full_cycle_reaches_judgment_and_wakes_at_check_time() {
    let workspace = CheckWorkspace::new();
    let config = config_for_full_cycle(1, 30);
    let context = workspace.context(&config);
    let interval = config.agent.wake_interval_seconds;
    let tool = snap_core::tools::RunCommand;

    // 제품 등록 경로: 기한을 넘긴 명령은 만료 전환으로 등록(세션 있는 항목).
    let outcome = tool
        .execute(
            &context,
            &serde_json::json!({"command": LONG_COMMAND, BACKGROUND_KEY: true}),
        )
        .await;
    assert!(
        matches!(outcome, ToolOutcome::Success { .. }),
        "expiry registers the entry as a transition: {outcome}"
    );
    assert_eq!(
        workspace.background().len(),
        1,
        "the expired command becomes one session entry"
    );
    // 점검 시각은 제품 등록과 같이 고정 시계(등록 시각 + 주기)에 정해짐.
    let registered_at = workspace.clock().now_seconds();

    // 도달 전: 가짜 시간이 점검 시각 전이면 확인하지 않음(wake 0개).
    let mut record = MessageRecord::new();
    let wakes = tick(&mut record, &context);
    assert_eq!(wakes, 0, "before the check time nothing wakes");

    // 실제 종료: 자식이 끝날 때까지 잠깐 기다림(점검은 종료 확인이 있어야 wake).
    thread::sleep(Duration::from_secs(3));

    // 가짜 시간을 등록 시각 + 주기 너머로 옮겨 점검 시각 도달을 만듦.
    workspace.clock().advance_to(registered_at + interval + 1);

    // 도달 후: 판단(종료+완결)이 wake로 이어지고 결과 한 줄이 기록에 쌓임.
    let mut record = MessageRecord::new();
    let wakes = tick(&mut record, &context);
    assert_eq!(wakes, 1, "the due entry wakes exactly once");
    let line = record
        .messages()
        .iter()
        .find(|message| message.content.contains(WAKE_CHECK_MARK));
    let Some(line) = line else {
        panic!("the wake line reaches the record");
    };
    // 결과 본문 형식: 「명령: 종료 코드」 뒤 줄바꿈, 그 줄에 표준 출력+표준 오류 합본(줄바꿈 없음, 둘 다 빈 문자열일 수 있음).
    assert!(
        line.content.contains(LONG_COMMAND),
        "the wake line carries the command: {}",
        line.content
    );
    let snapshot = workspace.background().snapshot();
    assert_eq!(
        snapshot[0].state,
        BackgroundState::EndedUnknown,
        "the entry is marked ended after the wake"
    );
}
