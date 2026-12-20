//! 모드 3종에 맞는 감시 체제 조립. 자동 모드는 교정 배선 감시체로 감쌈.

use std::sync::Arc;

use serde_json::Value;
use snap_core::config::MonitorSettings;
use snap_core::config::correction_loop;
use snap_core::llm::ChunkDelta;
use snap_core::monitor::BreakFlagHandle;
use snap_core::monitor::CompositeMonitor;
use snap_core::monitor::CorrectionMode;
use snap_core::monitor::CorrectionWiring;
use snap_core::monitor::Detection;
use snap_core::monitor::LimitExceededFlag;
use snap_core::monitor::Monitor;
use snap_core::monitor::MonitorEventSink;
use snap_core::monitor::MonitorWire;
use snap_core::monitor::chunk_monitor_set;

use super::super::wiring_pass::correction_handler;

/// 모드 3종에 맞춰 감시 태스크에 넘길 체제를 한 자리에 모은 열거형.
/// 감시 태스크는 감시체 하나로 받아야 하므로, 모드별 체제를 여기서 감쌈.
enum MonitorSet {
    /// 자동 모드: 교정 배선 감시체.
    Wiring(CorrectionWiring),
    /// 감시 조합(감지만 모드·완전 끄기).
    Set(CompositeMonitor),
}

impl Monitor for MonitorSet {
    /// 델타 감시: 조합에 이어 보냄.
    fn on_chunk(&mut self, chunk: &ChunkDelta) -> Detection {
        match self {
            Self::Wiring(wiring) => wiring.on_chunk(chunk),
            Self::Set(set) => set.on_chunk(chunk),
        }
    }

    /// 스텝 감시: 조합에 이어 보냄.
    fn on_step(&mut self, tool_name: &str, arguments: &Value) -> Detection {
        match self {
            Self::Wiring(wiring) => wiring.on_step(tool_name, arguments),
            Self::Set(set) => set.on_step(tool_name, arguments),
        }
    }
}

/// 모드 3종에 맞는 감시 체제를 조립해 감시 태스크를 띄움.
/// 끊기 표시 손은 감시-교정 배선과 함께 써야 재요청이 동작함.
#[must_use]
pub fn monitor_set_for(
    settings: &MonitorSettings,
    limit: Arc<LimitExceededFlag>,
    break_flag: BreakFlagHandle,
    events: Arc<dyn MonitorEventSink>,
) -> MonitorWire {
    MonitorWire::spawn(monitor_set(settings, limit, break_flag, events))
}

/// 모드 3종에 맞는 감시 체제를 한 자리에 조립함. 체제 종류가 달라 열거형으로 모음.
fn monitor_set(
    settings: &MonitorSettings,
    limit: Arc<LimitExceededFlag>,
    break_flag: BreakFlagHandle,
    events: Arc<dyn MonitorEventSink>,
) -> MonitorSet {
    match settings.mode {
        CorrectionMode::DetectAndCorrect => MonitorSet::Wiring(CorrectionWiring::new(
            Box::new(chunk_monitor_set(&settings.rules)),
            correction_loop(settings),
            correction_handler(Arc::clone(&limit)),
            limit,
            break_flag,
            events,
        )),
        CorrectionMode::DetectOnly | CorrectionMode::Off => {
            MonitorSet::Set(chunk_monitor_set(&settings.rules))
        }
    }
}
