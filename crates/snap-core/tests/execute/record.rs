//! `execute` 호출 기록 시험. `[execute][i/total]` 형식·200자 잘림·요청 기록 배치를 확인함.

use std::path::Path;

use serde_json::json;

use snap_core::agent::MessageRecord;
use snap_core::agent::RecordedToolCall;
use snap_core::agent::record_tool_results;
use snap_core::consts::execute::EXECUTE_CALL_PREFIX;
use snap_core::consts::execute::EXECUTE_SUMMARY_MAX_CHARS;
use snap_core::locale::tools::TOOL_TRUNCATED_MARK;
use snap_core::tools::CallLog;
use snap_core::tools::ExecuteScript;
use snap_core::tools::ScriptCall;
use snap_core::tools::Tool;

use crate::materials;
use crate::registry::registry_with_execute;

/// 기록 재료 호출 하나를 만듦. 엔진 워커가 모아 준 호출과 같은 형태.
fn call(name: &str, text: &str) -> ScriptCall {
    ScriptCall {
        name: name.to_owned(),
        text: text.to_owned(),
    }
}

#[test]
fn call_log_lines_have_index_and_total() {
    let log = CallLog::new();
    log.push(&call("read_file", "one"));
    log.push(&call("grep", "two"));

    let lines = log.take_lines();

    assert_eq!(lines.len(), 2, "two recorded lines");
    assert!(
        lines[0].starts_with(&format!("{EXECUTE_CALL_PREFIX}[1/2]")),
        "first line carries index 1/2: {}",
        lines[0]
    );
    assert!(
        lines[1].starts_with(&format!("{EXECUTE_CALL_PREFIX}[2/2]")),
        "second line carries index 2/2: {}",
        lines[1]
    );
}

#[test]
fn call_log_summary_cuts_to_200_chars() {
    let log = CallLog::new();
    let long = "가".repeat(EXECUTE_SUMMARY_MAX_CHARS + 50);
    log.push(&call("read_file", &long));

    let lines = log.take_lines();

    assert_eq!(lines.len(), 1, "one recorded line");
    let summary = lines[0]
        .split_once(" read_file ")
        .map(|(_, rest)| rest)
        .unwrap_or_default();
    let keep: String = "가".repeat(EXECUTE_SUMMARY_MAX_CHARS);
    assert!(
        summary.starts_with(&keep) && summary.contains(TOOL_TRUNCATED_MARK.as_str()),
        "summary keeps 200 chars and adds the cut mark: {summary}"
    );
}

#[tokio::test]
async fn tool_records_script_calls_in_execute_format() {
    let dir = materials::working_dir_with_file("note.txt", "hello\n");
    let tool = ExecuteScript::new(crate::tools::read_only_registry());
    let config = materials::config();
    let approver = materials::ApproveAll;
    let kit = materials::Kit::new();
    let context = kit.context(dir.as_path(), &config, &approver);
    let script =
        r#"call("list_dir", {path: ""}); call("glob", {pattern: "**/note.txt", path: ""}); "ok";"#;

    let _ = tool.execute(&context, &json!({"script": script})).await;
    let lines = tool.call_lines();

    assert_eq!(lines.len(), 2, "two script calls recorded");
    assert!(
        lines[0].contains(&format!("{EXECUTE_CALL_PREFIX}[1/2] list_dir")),
        "first line shows call name and index: {}",
        lines[0]
    );
    assert!(
        lines[1].contains(&format!("{EXECUTE_CALL_PREFIX}[2/2] glob")),
        "second line shows call name and index: {}",
        lines[1]
    );
}

#[tokio::test]
async fn script_calls_land_only_in_request_record() {
    let dir = materials::working_dir_with_file("note.txt", "hello\n");
    let lines = record_lines("call(\"read_file\", {path: \"note.txt\"}); \"done\";", &dir).await;

    assert_eq!(lines.len(), 1, "one execute line in the record");
    assert!(
        lines[0].starts_with(&format!("{EXECUTE_CALL_PREFIX}[1/1]")),
        "record line keeps the execute format: {}",
        lines[0]
    );
}

/// `execute` 호출을 루프 기록 창구로 돌린 뒤 `[execute]` 줄만 모음.
async fn record_lines(script: &str, working_dir: &Path) -> Vec<String> {
    let registry = registry_with_execute();
    let config = materials::config();
    let approver = materials::ApproveAll;
    let kit = materials::Kit::new();
    let context = kit.context(working_dir, &config, &approver);
    let call = RecordedToolCall::new(None, "execute", &json!({"script": script}).to_string());
    let mut record = MessageRecord::new();
    record.start("규범", None, "과제");

    record_tool_results(&mut record, &[call], &registry, &context, false).await;

    record
        .messages()
        .iter()
        .flat_map(|message| message.content.lines())
        .filter(|line| line.starts_with(EXECUTE_CALL_PREFIX))
        .map(str::to_owned)
        .collect()
}
