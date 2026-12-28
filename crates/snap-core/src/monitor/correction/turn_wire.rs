//! 턴 감시 배선 조립 정본.
//! 서버와 대화형 CLI가 같은 감시·교정 배선과 스텝 공유 손을 쓰도록 한곳에 모음.

use std::sync::Arc;

use crate::config::MonitorSettings;
use crate::config::correction_loop;
use crate::monitor::StepMonitorContext;
use crate::monitor::correct::CorrectionMode;
use crate::monitor::correction::events::BreakFlagHandle;
use crate::monitor::correction::limit::BreakFlag;
use crate::monitor::correction::limit::LimitExceededFlag;
use crate::monitor::correction::pass::correction_handler;
use crate::monitor::correction::wiring::CorrectionWiring;
use crate::monitor::correction::wiring::EventSinkHandle;
use crate::monitor::task::MonitorWire;
use crate::monitor::task_handle::MonitorTaskHandle;
use crate::monitor::wiring_sets::chunk_monitor_set;

/// 한 턴의 델타 감시·자동 교정 배선 묶음. 스텝 경로와 같은 공유 손을 씀.
pub struct TurnMonitorBundle {
    /// 델타 사본을 받는 감시 배선.
    pub wire: MonitorWire,

    /// 감시 태스크 완료 대기 손.
    pub task: MonitorTaskHandle,

    /// 도구 왕복에 심을 감시-교정 공유 손 묶음.
    pub step_context: StepMonitorContext,
}

/// 감시 설정과 이벤트 창구로 한 턴용 델타 감시·교정 배선을 띄움.
/// `DetectOnly`와 `DetectAndCorrect` 모두 `CorrectionWiring`을 거쳐 감지 이벤트가 창구로 흐르게 함.
#[must_use]
pub fn spawn_turn_monitor(
    settings: &MonitorSettings,
    events: EventSinkHandle,
) -> TurnMonitorBundle {
    let limit = Arc::new(LimitExceededFlag::new());
    let break_flag: BreakFlagHandle = Arc::new(BreakFlag::new());
    let handler = correction_handler(Arc::clone(&limit));
    let wiring = CorrectionWiring::new(
        Box::new(chunk_monitor_set(&settings.rules)),
        correction_loop(settings),
        Arc::clone(&handler),
        Arc::clone(&limit),
        Arc::clone(&break_flag),
        Arc::clone(&events),
    );
    let (wire, task) = MonitorWire::spawn_tracked(wiring);
    let step_context = StepMonitorContext {
        break_flag,
        limit,
        events,
        handler,
    };
    TurnMonitorBundle {
        wire,
        task,
        step_context,
    }
}

/// 자동 교정 재요청 감싼기를 씌울지 판정. 감시 활성과 자동 교정 모드가 모두 참일 때만 참.
#[must_use]
pub const fn corrects_with_reissue(settings: &MonitorSettings) -> bool {
    settings.monitoring_active() && matches!(settings.mode, CorrectionMode::DetectAndCorrect)
}
