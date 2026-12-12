//! locale 키 사용 시험. 승인 설명·스키마 설명·명령 원문 표시를 확인함.

use snap_core::locale::run::APPROVAL_ACTION_COMMAND;
use snap_core::locale::run::RUN_COMMAND_SCHEMA_COMMAND;
use snap_core::tools::RunCommand;
use snap_core::tools::Tool;

#[test]
fn approval_action_description_comes_from_locale_key() {
    let action = snap_core::tools::command_action("run_command", "command-run", "echo a", "dir");

    assert_eq!(
        action.description, APPROVAL_ACTION_COMMAND,
        "command action description is the locale key"
    );
}

#[test]
fn schema_descriptions_use_locale_keys() {
    let schema = RunCommand.schema();
    let properties = schema
        .get("properties")
        .and_then(serde_json::Value::as_object)
        .expect("test schema has properties");

    let command = properties
        .get("command")
        .and_then(|value| value.get("description"))
        .and_then(serde_json::Value::as_str)
        .expect("test schema has command description");

    assert_eq!(
        command, RUN_COMMAND_SCHEMA_COMMAND,
        "schema description is the locale key"
    );
    assert!(
        !properties.contains_key("stdin"),
        "schema must not expose a stdin argument"
    );
}

#[test]
fn approval_request_shows_command_and_working_dir_verbatim() {
    let command = "echo 한·글자 100% & dir";
    let working_dir = "C:\\Workspace\\agent-snap";

    let action =
        snap_core::tools::command_action("run_command", "command-run", command, working_dir);

    assert_eq!(action.command, command, "command string stays verbatim");
    assert_eq!(
        action.working_dir, working_dir,
        "working directory stays verbatim"
    );
}
