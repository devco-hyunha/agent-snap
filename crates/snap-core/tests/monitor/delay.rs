//! 감시 켬·끔 표시 지연 비교. 늦은 감시를 붙여도 표시 경로의 지연이 늘지 않는지 확인.

use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;
use std::time::Instant;

use snap_core::llm::ChunkDelta;
use snap_core::llm::RestoreReceiver;
use snap_core::llm::SharedDeltaHook;
use snap_core::llm::StreamReceiver;
use snap_core::monitor::Monitor;
use snap_core::monitor::MonitorWire;

use crate::materials::SlowMonitor;
use crate::materials::chunk;
use crate::materials::collecting;
use crate::materials::lock_of;

/// 표시 지연 비교에 쓰는 조각 수.
const CHUNKS: usize = 24;

/// 감시 켬·끔 표시 지연 비교에 쓰는 여유 한도.
/// 감시 태스크가 표시를 막는 방식이라면 조각당 늦음이 밀리초 단위로 쌓인다.
const LIMIT: Duration = Duration::from_millis(100);

/// 늦은 감시를 붙여도 표시 훅의 지연이 늘지 않는지 확인.
#[tokio::test(flavor = "current_thread")]
async fn slow_monitor_does_not_delay_display_hook() {
    // 감시 꺼짐 기준: 감시 없이 표시 훅 시간만 잰다.
    let without = display_cost(None::<SlowMonitor>).await;
    // 감시 켬: 같은 표시 경로에 늦은 감시 태스크를 함께 띄운다.
    let with = display_cost(Some(SlowMonitor)).await;

    assert!(
        with <= without + LIMIT,
        "감시 켬 표시 지연이 켬 없음보다 크게 늘지 않음: 켬 {} /끔 {}",
        with.as_micros(),
        without.as_micros()
    );
}

/// 늦은 감시가 붙어도 표시가 감시 완료를 기다리지 않는지 확인.
#[tokio::test(flavor = "current_thread")]
async fn display_does_not_wait_for_the_monitor() {
    let (monitor, seen) = collecting();
    let wire = MonitorWire::spawn(monitor);

    // 표시 훅은 요청을 넘기고 바로 다음 조각으로 간다(감시 완료를 기다리지 않음).
    let start = Instant::now();
    for index in 0..CHUNKS {
        let text = format!("다{index}");
        wire.send(&chunk(&text));
        tokio::task::yield_now().await;
    }
    let display = start.elapsed();

    let seen = lock_of(&seen);
    assert_eq!(
        seen.len(),
        CHUNKS,
        "표시는 감시 완료와 무관하게 모든 요청을 넘김: {}",
        seen.len()
    );
    assert!(
        display <= LIMIT,
        "표시 훅은 감시 대기 없이 통과함: {}us",
        display.as_micros()
    );
}

/// 조각마다 표시 훅이 도는 시간을 잰다. 감시를 주면 같은 경로에 감시 태스크를 함께 띄운다.
#[allow(clippy::expect_used)]
async fn display_cost<M>(monitor: Option<M>) -> Duration
where
    M: Monitor + Send + 'static,
{
    // 표시 경로: 채널이 가득 차도 막히지 않는 배선을 훅 슬롯에 얹는다.
    let wire = monitor.map(MonitorWire::spawn);
    let hook: SharedDeltaHook = Arc::new(Mutex::new(Box::new(move |chunk: &ChunkDelta| {
        if let Some(wire) = &wire {
            wire.send(chunk);
        }
    })));
    let mut receiver = RestoreReceiver::new(Instant::now()).with_delta_hook_slot(hook);

    // 단일 실행기로 재어 감시 태스크와 표시가 같은 실행 흐름에 있게 한다.
    let start = Instant::now();
    for index in 0..CHUNKS {
        let payload = format!(r#"{{"choices":[{{"delta":{{"content":"가"}}}}],"index":{index}}}"#);
        let line = format!("data: {payload}\n\n");
        receiver.push(line.as_bytes()).expect("test pushes a chunk");
    }
    let display = start.elapsed();
    receiver.finish().expect("test finishes stream");

    // 감시 태스크가 뒤늦게 도는 만큼 잠깐 양보를 준다.
    for _ in 0..8 {
        tokio::task::yield_now().await;
    }
    display
}
