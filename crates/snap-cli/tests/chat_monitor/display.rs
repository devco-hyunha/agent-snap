//! 표시 콜백 시험. 훅이 조각마다 표시 콜백을 순서대로 한 번씩 부르는지 확인.

#[path = "../src/chat_monitor/mod.rs"]
#[allow(dead_code)] // 시험에선 배선 훅만 쓰고 나머지는 쓰지 않음
mod chat_monitor;
#[path = "../src/wiring_pass.rs"]
#[allow(dead_code)] // 배선 훅이 참조하는 감싼기 선택 모듈이라 함께 읽어 둠
mod wiring_pass;

mod materials;

use std::sync::Arc;
use std::sync::Mutex;

use snap_core::llm::ChunkDelta;
use snap_core::llm::FieldText;

use chat_monitor::delta_hook::delta_monitor_hook_with_set;
use materials::Counter;
use materials::SeenTexts;
use materials::chunk;
use materials::locked;

/// 프로덕션 훅은 조각마다 표시 콜백을 먼저 부름(감시와 무관하게 표시가 모임).
#[tokio::test(flavor = "current_thread")]
async fn hook_shows_every_chunk_before_monitoring() {
    let shown: SeenTexts = Arc::new(Mutex::new(Vec::new()));
    let calls = Counter::new();
    let sink = Arc::clone(&shown);
    let counted = calls.clone();
    let mut hook = delta_monitor_hook_with_set(
        true,
        snap_core::monitor::CompositeMonitor::new(),
        move |chunk: &ChunkDelta| {
            counted.bump();
            if let FieldText::Text(text) = &chunk.content {
                sink.lock()
                    .unwrap_or_else(|error| error.into_inner())
                    .push(text.clone());
            }
        },
    );

    hook.on_delta(&chunk("가"));
    hook.on_delta(&chunk("나"));

    assert_eq!(
        locked(&shown),
        vec!["가".to_owned(), "나".to_owned()],
        "표시는 조각 순서대로 모임"
    );
    assert_eq!(calls.count(), 2, "조각 수만큼 표시 콜백이 불림");
}

/// 프로덕션 훅은 조각마다 표시 콜백을 한 번만 부름.
#[tokio::test(flavor = "current_thread")]
async fn hook_calls_display_once_per_chunk() {
    let calls = Counter::new();
    let counted = calls.clone();
    let mut hook = delta_monitor_hook_with_set(
        false,
        snap_core::monitor::CompositeMonitor::new(),
        move |_| counted.bump(),
    );

    hook.on_delta(&chunk("다"));

    assert_eq!(calls.count(), 1, "조각 하나에 표시 콜백은 한 번만 불림");
}