//! 스텝 감시 조합 조립과 모드 분기.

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
use crate::monitor::LimitExceededFlag;
use crate::monitor::Monitor;
use crate::monitor::MonitorEventSink;
use crate::monitor::NoEventSink;
use crate::monitor::step_monitor_set;
use crate::tools::ToolContext;

/// 스텝 감시 조합을 모드에 맞춰 만듦.
/// 감시가 도는 자동 모드면 교정 배선 감시체(감지 → 교정 루프 → 재요청),
/// 감시가 도는 감시 전용 모드면 도구 반복 조합, 감시가 안 도는 상태면 감지 없음 체제.
/// 감시가 도는지 판정 정본은 `MonitorSettings::monitoring_active`(켜짐+모드)로, 델타 경로와 같은 기준.
pub(crate) fn step_step_monitor(context: &ToolContext<'_>) -> StepMonitor {
    let monitor = &context.config.monitor;
    if !monitor.monitoring_active() {
        return StepMonitor::Off;
    }
    if monitor.mode == CorrectionMode::DetectAndCorrect {
        let (handler, limit, break_flag, events) = match context.monitor_state() {
            Some(ctx) => (
                Arc::clone(&ctx.handler),
                Arc::clone(&ctx.limit),
                Arc::clone(&ctx.break_flag),
                Arc::clone(&ctx.events) as Arc<dyn MonitorEventSink>,
            ),
            None => (
                Arc::new(|_: &CorrectionEvent| true) as CorrectionHandler,
                Arc::new(LimitExceededFlag::new()),
                Arc::new(BreakFlag::new()) as BreakFlagHandle,
                Arc::new(NoEventSink) as Arc<dyn MonitorEventSink>,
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
        StepMonitor::Plain(step_monitor_set(&monitor.rules))
    }
}

/// 모드별 스텝 감시 체제. 자동은 배선 감시체, 감시 전용은 도구 반복 조합, 감시 꺼짐은 감지 없음.
pub(crate) enum StepMonitor {
    /// 자동 모드: 교정 배선 감시체.
    Wiring(CorrectionWiring),
    /// 감시 전용 모드: 도구 반복 조합.
    Plain(CompositeMonitor),
    /// 감시가 안 도는 상태: 감시 자체가 돌지 않음(델타 경로와 같은 기준).
    Off,
}

impl Monitor for StepMonitor {
    /// 청크 감시는 이 경로에서 쓰지 않음(스텝 경로만 씀).
    fn on_chunk(&mut self, chunk: &crate::llm::ChunkDelta) -> crate::monitor::Detection {
        match self {
            Self::Wiring(wiring) => wiring.on_chunk(chunk),
            Self::Plain(set) => set.on_chunk(chunk),
            Self::Off => crate::monitor::Detection::None,
        }
    }

    /// 스텝 감시: 고른 체제에 이어 보냄.
    fn on_step(
        &mut self,
        tool_name: &str,
        arguments: &serde_json::Value,
    ) -> crate::monitor::Detection {
        match self {
            Self::Wiring(wiring) => wiring.on_step(tool_name, arguments),
            Self::Plain(set) => set.on_step(tool_name, arguments),
            Self::Off => crate::monitor::Detection::None,
        }
    }
}

/// 스텝 감시: 도구 호출 하나를 감시 조합에 넘김. 인자는 실행 경로와 같은 해석기를 씀.
/// 자동 모드 감시 조합은 감지 결과를 교정 루프·이벤트·재요청까지 이어 감.
pub(crate) fn watch_tool_step(monitor: &mut impl Monitor, call: &RecordedToolCall) {
    let Some(arguments) = parse_tool_arguments(&call.arguments) else {
        return;
    };
    monitor.on_step(&call.name, &arguments);
}
