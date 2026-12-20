//! 감시 채널 드롭 정책 확인. 감시 태스크가 늦을 때 새 감시 요청만 버리고 개수를 남기는지 확인.

use snap_core::monitor::MonitorWire;

use crate::materials::SlowMonitor;
use crate::materials::chunk;
use crate::materials::collecting;
use crate::materials::lock_of;

/// 채널이 가득 차면 새 감시 요청이 버려지고 버린 개수가 남는지 확인.
#[tokio::test]
async fn full_channel_drops_new_requests_and_counts_them() {
    let wire = MonitorWire::spawn(SlowMonitor);

    for index in 0..80 {
        let text = format!("가{index}");
        wire.send(&chunk(&text));
    }

    let dropped = wire.dropped_count();
    assert!(
        dropped > 0,
        "감시 태스크가 늦으면 새 요청이 버려지고 개수가 남음: {dropped}"
    );
}

/// 버린 요청 수 세기 공유 손이 배선 밖(표시 경로)에서 같은 세기를 읽는지 확인.
#[tokio::test]
async fn dropped_count_is_readable_through_shared_handle() {
    let wire = MonitorWire::spawn(SlowMonitor);
    let shared = wire.shared();

    for index in 0..80 {
        let text = format!("나{index}");
        wire.send(&chunk(&text));
    }

    let shared_count = *shared.lock().unwrap_or_else(|error| error.into_inner());
    assert!(
        shared_count > 0,
        "표시 경로가 읽는 공유 손도 같은 버림 세기를 반영: {shared_count}"
    );
    assert_eq!(
        shared_count,
        wire.dropped_count(),
        "공유 손과 메서드 값이 같음"
    );
}

/// 버려지지 않고 들어간 요청은 감시 태스크까지 닿는지 확인.
#[tokio::test]
async fn accepted_requests_reach_the_monitor_task() {
    let (monitor, seen) = collecting();
    let wire = MonitorWire::spawn(monitor);

    for index in 0..3 {
        let text = format!("나{index}");
        wire.send(&chunk(&text));
    }

    // 감시 태스크가 채널을 비울 한 번의 양보. 대기 루프를 쓰지 않아 결정적.
    tokio::task::yield_now().await;

    let seen = lock_of(&seen);
    assert!(!seen.is_empty(), "감시 태스크가 들어간 요청을 받음");
    assert_eq!(seen.len(), 3, "버려지지 않은 요청은 모두 감");
    assert_eq!(wire.dropped_count(), 0, "여유 있는 채널은 버리지 않음");
}
