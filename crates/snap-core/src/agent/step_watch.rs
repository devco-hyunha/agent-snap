//! 스텝 감시 조합 조립과 모드 분기. 턴 전체 수명으로 `ToolRepeatMonitor`를 유지.

use std::sync::Arc;

use crate::agent::arguments::parse_tool_arguments;
use crate::agent::types::RecordedToolCall;
use crate::config::correction_loop;
use crate::monitor::BreakFlag;
use crate::monitor::BreakFlagHandle;
use crate::monitor::CompositeMonitor;
use crate::monitor::CorrectionEvent;
use crate::monitor::CorrectionHandler;
use crate::monitor::CorrectionMode;
use crate::monitor::CorrectionWiring;
use crate::monitor::Detection;
use crate::monitor::LimitExceededFlag;
use crate::monitor::Monitor;
use crate::monitor::MonitorEvent;
use crate::monitor::MonitorEventSink;
use crate::monitor::NoEventSink;
use crate::monitor::step_monitor_set;
use crate::tools::ToolContext;

/// 스텝 감시 조합을 모드에 맞춰 만듦.
/// 자동 모드는 교정 배선 감시체, `detect-only`는 이벤트 싱크가 붙은 도구 반복 조합, 꺼짐은 Off.
pub(crate) fn step_step_monitor(context: &ToolContext<'_>) -> StepMonitor {
    let monitor = &context.config.monitor;
    if !monitor.monitoring_active() {
        return StepMonitor::Off;
    }
    let events: Arc<dyn MonitorEventSink> = match context.monitor_state() {
        Some(ctx) => Arc::clone(&ctx.events) as Arc<dyn MonitorEventSink>,
        None => Arc::new(NoEventSink) as Arc<dyn MonitorEventSink>,
    };
    if monitor.mode == CorrectionMode::DetectAndCorrect {
        let (handler, limit, break_flag) = match context.monitor_state() {
            Some(ctx) => (
                Arc::clone(&ctx.handler),
                Arc::clone(&ctx.limit),
                Arc::clone(&ctx.break_flag),
            ),
            None => (
                Arc::new(|_: &CorrectionEvent| true) as CorrectionHandler,
                Arc::new(LimitExceededFlag::new()),
                Arc::new(BreakFlag::new()) as BreakFlagHandle,
            ),
        };
        StepMonitor::Wiring(CorrectionWiring::new(
            Box::new(step_monitor_set(&monitor.rules)),
            correction_loop(monitor),
            handler,
            limit,
            break_flag,
            events,
        ))
    } else {
        StepMonitor::Plain(step_monitor_set(&monitor.rules), events)
    }
}

/// 모드별 스텝 감시 체제.
pub(crate) enum StepMonitor {
    /// 자동 모드: 교정 배선 감시체.
    Wiring(CorrectionWiring),
    /// 감시 전용 모드: 도구 반복 조합과 감지 이벤트 싱크.
    Plain(CompositeMonitor, Arc<dyn MonitorEventSink>),
    /// 감시 꺼짐.
    Off,
}

impl Monitor for StepMonitor {
    fn on_chunk(&mut self, chunk: &crate::llm::ChunkDelta) -> Detection {
        match self {
            Self::Wiring(wiring) => wiring.on_chunk(chunk),
            Self::Plain(set, _) => set.on_chunk(chunk),
            Self::Off => Detection::None,
        }
    }

    fn on_step(&mut self, tool_name: &str, arguments: &serde_json::Value) -> Detection {
        match self {
            Self::Wiring(wiring) => wiring.on_step(tool_name, arguments),
            Self::Plain(set, events) => {
                let detection = set.on_step(tool_name, arguments);
                if let Detection::Found(ref hit) = detection {
                    let _ = events.record(MonitorEvent::Detection(hit));
                }
                detection
            }
            Self::Off => Detection::None,
        }
    }
}

/// 턴 전체 수명의 스텝 감시기에 도구 호출 하나를 전달(라운드 간 반복 상태 유지).
pub(crate) fn watch_tool_step_in_context(context: &ToolContext<'_>, call: &RecordedToolCall) {
    let Some(arguments) = parse_tool_arguments(&call.arguments) else {
        return;
    };
    let Ok(mut guard) = context.step_monitor.lock() else {
        return;
    };
    let monitor = guard.get_or_insert_with(|| step_step_monitor(context));
    monitor.on_step(&call.name, &arguments);
}
