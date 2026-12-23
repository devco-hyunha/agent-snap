//! 실시간 감사 기록 쓰기 확인. 도구 호출·상태 변화가 감사 파일에 한 줄씩 남고
//! 단계 번호가 순서대로 늘며, 서로 다른 세션은 각자 파일로 나뉜다.

use crate::audit_materials::audit_lines_at;
use crate::audit_materials::audit_path;
use crate::audit_materials::recorder_at;
use crate::workspace::workspace;

const SESSION_ID: &str = "sess-audit";

/// 도구 호출 두 번이 감사 파일에 한 줄씩 남고 단계가 0·1로 늘어남.
#[test]
fn tool_calls_land_as_two_lines_with_rising_steps() {
    let ws = workspace();
    let recorder = recorder_at(&ws, SESSION_ID);

    recorder.record_tool("read_file");
    recorder.record_tool("run_command");

    let lines = audit_lines_at(&audit_path(&ws, SESSION_ID));
    assert_eq!(lines.len(), 2, "one line per tool call");
    assert_eq!(lines[0]["step"], 0, "first step is zero");
    assert_eq!(lines[0]["kind"], "tool");
    assert_eq!(lines[0]["tool"], "read_file");
    assert_eq!(lines[1]["step"], 1, "steps rise by one");
    assert_eq!(lines[1]["tool"], "run_command");
}

/// 상태 변화 한 줄에는 도구 칸이 없고 상태 이름만 싣음.
#[test]
fn state_change_carries_the_state_name_only() {
    let ws = workspace();
    let recorder = recorder_at(&ws, SESSION_ID);

    recorder.record_state("language-mix");

    let lines = audit_lines_at(&audit_path(&ws, SESSION_ID));
    assert_eq!(lines[0]["kind"], "state");
    assert_eq!(lines[0]["state"], "language-mix");
    assert!(
        lines[0].get("tool").is_none(),
        "state lines carry no tool field"
    );
}

/// 도구 호출과 상태 변화가 섞여도 단계 번호가 한 줄에 하나씩 늘어남.
#[test]
fn steps_count_across_tool_and_state_records() {
    let ws = workspace();
    let recorder = recorder_at(&ws, SESSION_ID);

    recorder.record_tool("read_file");
    recorder.record_state("char-repetition");
    recorder.record_tool("write_file");

    let lines = audit_lines_at(&audit_path(&ws, SESSION_ID));
    let steps: Vec<Option<u64>> = lines.iter().map(|line| line["step"].as_u64()).collect();
    assert_eq!(
        steps,
        vec![Some(0), Some(1), Some(2)],
        "each record takes one step"
    );
}

/// 서로 다른 세션의 감사 기록이 각자 파일로 나뉨.
#[test]
fn sessions_keep_separate_audit_files() {
    let ws = workspace();
    let first = recorder_at(&ws, "sess-a");
    let second = recorder_at(&ws, "sess-b");

    first.record_tool("read_file");
    second.record_tool("run_command");

    let first_lines = audit_lines_at(&audit_path(&ws, "sess-a"));
    let second_lines = audit_lines_at(&audit_path(&ws, "sess-b"));
    assert_eq!(first_lines.len(), 1, "first session has its own line");
    assert_eq!(first_lines[0]["tool"], "read_file");
    assert_eq!(second_lines[0]["tool"], "run_command");
}

/// 도구 호출 기록과 상태 변화 기록이 섞여도 한 줄에 종류 칸이 하나씩만 감.
#[test]
fn each_record_carries_exactly_one_kind() {
    let ws = workspace();
    let recorder = recorder_at(&ws, SESSION_ID);

    recorder.record_tool("read_file");
    recorder.record_state("other");

    let lines = audit_lines_at(&audit_path(&ws, SESSION_ID));
    assert_eq!(lines[0]["kind"], "tool", "the tool line names tool");
    assert_eq!(lines[1]["kind"], "state", "the state line names state");
    assert!(
        lines[0].get("state").is_none() && lines[1].get("tool").is_none(),
        "each line keeps only its own field"
    );
}
