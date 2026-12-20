//! 도구 호출 반복 감시 시험 재료. 감시체와 스텝 실행 도우미만 담는 파일.

use serde_json::Value;
use snap_core::monitor::Detection;
use snap_core::monitor::DetectionCategory;
use snap_core::monitor::DetectionSignal;
use snap_core::monitor::Monitor;
use snap_core::monitor::ToolRepeatMonitor;

/// 빈 도구 호출 반복 감시체 하나.
pub(crate) fn monitor() -> ToolRepeatMonitor {
    ToolRepeatMonitor::default()
}

/// 스텝을 감시체에 넣고 첫 감지의 호출 신호 정보를 반환. 감지 없으면 없음.
pub(crate) fn step_hit(
    monitor: &mut ToolRepeatMonitor,
    tool_name: &str,
    arguments: Value,
) -> Option<(String, String, usize, usize)> {
    match monitor.on_step(tool_name, &arguments) {
        Detection::None => None,
        Detection::Found(hit) => {
            assert_eq!(
                hit.category,
                DetectionCategory::ToolCallRepetition,
                "범주는 도구 호출 반복"
            );
            match hit.signal {
                DetectionSignal::ToolCall {
                    name,
                    arguments,
                    repeats,
                    streak_step,
                } => Some((name, arguments, repeats, streak_step)),
                other => panic!("unexpected signal: {other:?}"),
            }
        }
    }
}
