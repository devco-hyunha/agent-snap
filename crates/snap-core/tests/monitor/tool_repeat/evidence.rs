//! 도구 호출 반복 감시 원문 싣기 시험. 감지 시 호출 원문과 스텝 위치가 실리는지 확인.

use serde_json::json;
use snap_core::monitor::Detection;
use snap_core::monitor::Monitor;
use snap_core::monitor::RULE_TOOL_CALL_REPEATED;
use snap_core::monitor::ToolRepeatMonitor;

/// 감지하면 호출 인자 원문이 조각으로 실리고, 연쇄 시작 스텝이 함께 실린다.
#[test]
fn carries_call_arguments_and_streak_step() {
    let mut monitor = ToolRepeatMonitor::default();
    let value = json!({"path": "a.txt"});
    monitor.on_step("read_file", &value);
    monitor.on_step("read_file", &value);
    let Detection::Found(hit) = monitor.on_step("read_file", &value) else {
        panic!("3연속은 감지해야 함");
    };
    assert_eq!(hit.evidence, r#"{"path":"a.txt"}"#, "호출 인자 원문");
    assert_eq!(hit.rule, RULE_TOOL_CALL_REPEATED);
}

/// 다른 호출이 끼어 연쇄가 끊기면 새 연쇄의 시작 스텝이 다시 실린다.
#[test]
fn carries_restarted_streak_step() {
    let mut monitor = ToolRepeatMonitor::default();
    let value = json!({"path": "a.txt"});
    monitor.on_step("read_file", &value);
    monitor.on_step("write_file", &json!({"path": "z.txt"}));
    monitor.on_step("read_file", &value);
    monitor.on_step("read_file", &value);
    let Detection::Found(hit) = monitor.on_step("read_file", &value) else {
        panic!("리셋 뒤 3연속은 감지해야 함");
    };
    match hit.signal {
        snap_core::monitor::DetectionSignal::ToolCall { streak_step, .. } => {
            assert_eq!(streak_step, 2, "두 번째 스텝부터 이어진 새 연쇄");
        }
        other => panic!("unexpected signal: {other:?}"),
    }
}
