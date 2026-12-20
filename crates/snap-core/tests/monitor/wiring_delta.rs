//! 델타 감시 배선 시험. 프로덕션 델타 훅과 같은 모양으로 델타 사본이 감시 태스크에
//! 도달하고, 켬·꺼짐 분기가 그 도달을 갈라함을 확인.

use std::time::Duration;
use std::time::Instant;

use snap_core::consts::monitor::MONITOR_ENABLED_DEFAULT;
use snap_core::monitor::Detection;

use crate::materials::CHUNK_COUNT;
use crate::materials::DELAY_LIMIT;
use crate::materials::SeenDetections;
use crate::materials::chunk;
use crate::materials::lock_of;
use crate::materials::spawned_detect_feed;
use crate::materials::spawned_feed;

/// 감시 조합의 감지 결과를 잠금 손에서 복사해 꺼냄.
fn lock_of_detections(values: &SeenDetections) -> Vec<Detection> {
    values
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .clone()
}

/// 켜져 있으면 델타가 감시 태스크에 도달함(모은 본문 개수로 확인).
#[tokio::test(flavor = "current_thread")]
async fn enabled_hook_sends_delta_to_monitor_task() {
    let (feed, seen) = spawned_feed(true);
    for index in 0..CHUNK_COUNT {
        feed.on_delta(&chunk(&format!("{index}가")));
    }
    yield_to_monitor().await;

    let texts = lock_of(&seen);
    assert_eq!(
        texts.len(),
        CHUNK_COUNT,
        "켜짐에서는 조각 수만큼 감시 태스크에 도달: {}",
        texts.len()
    );
}

/// 꺼져 있으면 델타가 감시 태스크에 도달하지 않음(모은 본문이 없음).
#[tokio::test(flavor = "current_thread")]
async fn disabled_hook_sends_nothing_to_monitor_task() {
    let (feed, seen) = spawned_feed(false);
    for index in 0..CHUNK_COUNT {
        feed.on_delta(&chunk(&format!("{index}가")));
    }
    yield_to_monitor().await;

    assert!(
        lock_of(&seen).is_empty(),
        "꺼짐에서는 감시 태스크에 조각이 가지 않음"
    );
}

/// 켜져 있으면 감시 조합의 감지 결과가 나옴.
#[tokio::test(flavor = "current_thread")]
async fn enabled_hook_lets_monitor_detect() {
    let (feed, detected, _seen) = spawned_detect_feed(true);
    feed.on_delta(&chunk("본문 안에 漢字"));
    yield_to_monitor().await;

    let found = lock_of_detections(&detected);
    assert!(
        found.iter().any(|hit| matches!(hit, Detection::Found(_))),
        "켜짐에서는 감지 결과가 발생함: {found:?}"
    );
}

/// 감시 켬 기본값은 상수 자리에 그대로 있음(값이 바뀌면 프로덕션 감시 켬이 같이 바뀜).
#[test]
fn enabled_constant_defaults_true() {
    const { assert!(MONITOR_ENABLED_DEFAULT) };
}

/// 켬·꺼짐 별 표시 경로 지연 차이가 한도 안임.
#[tokio::test(flavor = "current_thread")]
async fn enabled_and_disabled_display_cost_match() {
    let without = display_cost(false);
    let with = display_cost(true);

    assert!(
        with <= without + DELAY_LIMIT,
        "켜짐 표시 지연이 꺼짐보다 크게 늘지 않음: 켬 {} /꺼짐 {}",
        with.as_micros(),
        without.as_micros()
    );
}

/// 표시 훅은 감시 완료를 기다리지 않음(조각을 넘기고 바로 통과).
#[tokio::test(flavor = "current_thread")]
async fn display_does_not_wait_for_monitor() {
    let (feed, seen) = spawned_feed(true);
    let start = Instant::now();
    for index in 0..CHUNK_COUNT {
        feed.on_delta(&chunk(&format!("다{index}")));
    }
    let display = start.elapsed();
    yield_to_monitor().await;

    assert_eq!(lock_of(&seen).len(), CHUNK_COUNT, "조각 수가 그대로 모임");
    assert!(
        display <= DELAY_LIMIT,
        "표시 훅은 감시 대기 없이 통과: {}us",
        display.as_micros()
    );
}

/// 켬·꺼짐 별 표시 훅 비용을 재는 자리. 감시가 켜져 있으면 감시 태스크도 함께 돎.
fn display_cost(enabled: bool) -> Duration {
    let (feed, _seen) = spawned_feed(enabled);
    let start = Instant::now();
    for index in 0..CHUNK_COUNT {
        feed.on_delta(&chunk(&format!("가{index}")));
    }
    start.elapsed()
}

/// 감시 태스크가 돌 시간 확보.
async fn yield_to_monitor() {
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
}
