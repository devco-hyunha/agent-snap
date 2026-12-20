//! 턴 감시 배선 조립. 델타 훅과 이번 턴 감시-교정 손을 함께 만듦.
//! 상한·끊기·이벤트 손은 재요청 감싼기와 스텝 경로가 같은 손을 쓰므로 호출부가 받음.

use std::path::Path;
use std::sync::Arc;

use snap_core::config::Config;
use snap_core::monitor::BreakFlagHandle;
use snap_core::monitor::CorrectionHandler;
use snap_core::monitor::LimitExceededFlag;
use snap_core::monitor::MonitorEventSink;

use super::super::super::chat_monitor::delta_hook::delta_monitor_hook;
use super::super::super::chat_monitor::turn_log::turn_event_log;
use super::super::super::chat_monitor::turn_log::turn_session_id;
use super::super::super::wiring_pass::correction_handler;
use super::super::delta_display::print_delta;

/// 이번 턴용 델타 감시 배선 훅과 감시-교정 손 묶음.
/// 감시 배선은 설정에서 조합을 조립해 감시 태스크로 넘김.
/// `drop_count`는 이번 턴 감시 채널이 버린 요청 수를 담는 확인용 공유 손(표시 경로가 조각마다 읽음).
#[must_use]
pub fn turn_hook(
    config: &Config,
    working_dir: &Path,
    drop_count: Arc<std::sync::atomic::AtomicUsize>,
) -> (
    super::super::super::chat_monitor::delta_hook::DeltaMonitorHook,
    TurnMonitorHands,
) {
    let session_id = turn_session_id();
    let events = turn_event_log(&config.monitor, working_dir, &session_id);
    let limit = Arc::new(LimitExceededFlag::new());
    let break_flag: BreakFlagHandle = Arc::new(snap_core::monitor::BreakFlag::new());
    let hook = delta_monitor_hook(
        &config.monitor,
        Arc::clone(&limit),
        Arc::clone(&break_flag),
        Arc::clone(&events),
        Arc::clone(&drop_count),
        |chunk| {
            print_delta(chunk);
        },
    );
    let hands = TurnMonitorHands {
        handler: correction_handler(Arc::clone(&limit)),
        limit,
        break_flag,
        events,
    };
    (hook, hands)
}

/// 이번 턴 감시-교정 공유 손 묶음. 델타 감시·재요청 감싼기·스텝 경로가 같은 손을 씀.
pub struct TurnMonitorHands {
    /// 상한 초과 표시 손. 델타 감시 배선과 재요청 감싼기가 함께 읽음.
    pub limit: Arc<LimitExceededFlag>,

    /// 감지 끊기 표시 손. 델타 감시 배선이 세우고 재요청 감싼기가 읽음.
    pub break_flag: BreakFlagHandle,

    /// 이벤트 세션 로그 창구 손.
    pub events: Arc<dyn MonitorEventSink>,

    /// 전략 적용 콜백. 상한 초과 표시가 서면 거짓을 돌림(알리고 중단).
    pub handler: CorrectionHandler,
}
