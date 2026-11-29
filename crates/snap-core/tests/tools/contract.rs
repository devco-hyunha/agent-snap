//! T1 시험: `Tool` 트레이트 계약 책임. 가짜 도구로 이름·설명·스키마·실행 왕복 확인.

use serde_json::json;

use snap_core::tools::Tool;
use snap_core::tools::ToolContext;
use snap_core::tools::success;

use crate::materials::FakeTool;
use crate::materials::approver;
use crate::materials::config;
use crate::materials::empty_success;
use crate::materials::test_dir;

#[test]
fn fake_tool_reports_name_description_schema() {
    let tool = FakeTool::new("read_file", false, empty_success());
    let working_dir = test_dir();
    let config = config();
    let approver = approver();
    let context = ToolContext::new(working_dir.as_path(), &config, &approver);

    assert_eq!(tool.name(), "read_file", "name is the registry key");
    assert!(!tool.description().is_empty(), "description is not empty");

    let schema = tool.schema();
    assert_eq!(schema["type"], "object", "schema is an object schema");
    assert_eq!(
        context.working_dir,
        working_dir.as_path(),
        "context keeps working dir"
    );
}

#[test]
fn executes_writes_flag_separates_read_and_write_tools() {
    let read_tool = FakeTool::new("read_file", false, empty_success());
    let write_tool = FakeTool::new("run_command", true, empty_success());

    assert!(
        !read_tool.executes_writes(),
        "read tool is not approval target"
    );
    assert!(
        write_tool.executes_writes(),
        "write tool is approval target"
    );
}

#[test]
fn execute_returns_outcome_with_injected_context() {
    let tool = FakeTool::new("read_file", false, success("본문".to_owned()));
    let working_dir = test_dir();
    let config = config();
    let approver = approver();
    let context = ToolContext::new(working_dir.as_path(), &config, &approver);

    let outcome = tool.execute(&context, &json!({"path": "a.txt"}));

    assert_eq!(
        outcome,
        success("본문".to_owned()),
        "execute returns tool outcome"
    );
}
