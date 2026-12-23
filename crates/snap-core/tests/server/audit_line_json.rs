//! 감사 한 줄 json 조립 확인. 없는 칸은 싣지 않고 있는 칸만 이름대로 싣는지 본다.

use snap_core::server::audit::line::json_of;
use snap_core::server::audit::types::AuditLine;

/// 도구 칸만 있는 한 줄에는 상태 칸이 없음.
#[test]
fn tool_line_carries_only_the_tool_field() {
    let text = json_of(&AuditLine {
        step: 3,
        kind: "tool".to_owned(),
        tool: Some("read_file".to_owned()),
        state: None,
    });

    assert!(text.contains("\"tool\""), "tool line carries tool");
    assert!(!text.contains("\"state\""), "tool line has no state");
    assert!(text.contains("\"step\":3"), "the step number is carried");
}

/// 상태 칸만 있는 한 줄에는 도구 칸이 없음.
#[test]
fn state_line_carries_only_the_state_field() {
    let text = json_of(&AuditLine {
        step: 3,
        kind: "state".to_owned(),
        tool: None,
        state: Some("other".to_owned()),
    });

    assert!(text.contains("\"state\""), "state line carries state");
    assert!(!text.contains("\"tool\""), "state line has no tool");
}
