//! 표시 경로 델타 훅. 조각마다 표시 콜백을 부르고, 감시가 도는 모드면 감시에도 넘김.

use std::sync::Arc;
use std::sync::Mutex;

use snap_core::config::MonitorSettings;
use snap_core::llm::ChunkDelta;
use snap_core::monitor::BreakFlagHandle;
use snap_core::monitor::LimitExceededFlag;
use snap_core::monitor::Monitor;
use snap_core::monitor::MonitorEventSink;
use snap_core::monitor::MonitorWire;

use super::mode_set::monitor_set_for;
use super::notice::LimitNotice;

/// 표시 경로 델타 훅과 감시 배선을 잇는 훅 하나.
/// 조각마다 표시 콜백을 먼저 부르고, 감시가 도는 모드면 감시 태스크에도 사본을 넘김(표시를 막지 않음).
pub struct DeltaMonitorHook {
    /// 감시가 도는지 여부(켜짐+모드 분기 결과). 꺼져 있으면 감시로 넘기지 않음.
    enabled: bool,

    /// 감시 배선. 켜져 있으면 사본을 넘김.
    wire: MonitorWire,

    /// 표시 콜백. 조각마다 먼저 부름.
    display: Box<dyn FnMut(&ChunkDelta) + Send>,
}

impl DeltaMonitorHook {
    /// 켬 여부와 감시 배선으로 훅을 만듦.
    #[must_use]
    pub const fn new(
        enabled: bool,
        wire: MonitorWire,
        display: Box<dyn FnMut(&ChunkDelta) + Send>,
    ) -> Self {
        Self {
            enabled,
            wire,
            display,
        }
    }

    /// 조각 하나: 표시를 먼저 부르고, 감시가 돌면 감시에도 넘김.
    pub fn on_delta(&mut self, chunk: &ChunkDelta) {
        (self.display)(chunk);
        if self.enabled {
            self.wire.send(chunk);
        }
    }
}

/// 설정에서 감시 배선 훅을 조립함. 자동 모드는 교정 배선 감시체로 감싸 교정 루프까지 거침.
/// `events`는 감지·교정 이벤트가 남을 세션 로그 창구.
/// `drop_count`는 이번 턴 감시 채널이 버린 요청 수를 담는 확인용 공유 손(표시 경로가 조각마다 읽음).
#[must_use]
pub fn delta_monitor_hook<F>(
    settings: &MonitorSettings,
    limit: Arc<LimitExceededFlag>,
    break_flag: BreakFlagHandle,
    events: Arc<dyn MonitorEventSink>,
    drop_count: Arc<std::sync::atomic::AtomicUsize>,
    display: F,
) -> DeltaMonitorHook
where
    F: FnMut(&ChunkDelta) + Send + 'static,
{
    let enabled = settings.monitoring_active();
    let wire = monitor_set_for(
        settings,
        Arc::clone(&limit),
        break_flag,
        Arc::clone(&events),
    );
    let notice = LimitNotice {
        limit,
        shown: Arc::new(Mutex::new(false)),
    };
    let wire_seen = wire.shared();
    let mut display = display;
    DeltaMonitorHook::new(
        enabled,
        wire,
        Box::new(move |chunk: &ChunkDelta| {
            display(chunk);
            notice.check();
            let dropped = *wire_seen.lock().unwrap_or_else(|error| error.into_inner());
            drop_count.store(dropped, std::sync::atomic::Ordering::Relaxed);
        }),
    )
}

/// 감시 조합을 정해 감시 배선 훅을 만듦. 프로덕션은 청크 조합, 확인은 다른 조합을 씀.
#[must_use]
pub fn delta_monitor_hook_with_set<M, F>(enabled: bool, set: M, display: F) -> DeltaMonitorHook
where
    M: Monitor + Send + 'static,
    F: FnMut(&ChunkDelta) + Send + 'static,
{
    DeltaMonitorHook::new(enabled, MonitorWire::spawn(set), Box::new(display))
}
