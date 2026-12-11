//! 확인 요청 동작 단위 조립. 도구 이름·동작 단위 키·로케일 문구·명령 문자열을 묶음.

use serde_json::Value;

use crate::consts::arguments::COMMAND_KEY;
use crate::consts::arguments::WORKING_DIR_KEY;
use crate::consts::rules::RULE_ACTION_COMMAND;
use crate::consts::rules::RULE_ACTION_EDIT;
use crate::consts::rules::RULE_ACTION_WRITE;
use crate::consts::tools::EDIT_FILE_TOOL_NAME;
use crate::consts::tools::RUN_COMMAND_TOOL_NAME;
use crate::consts::tools::WRITE_FILE_TOOL_NAME;
use crate::locale::run::APPROVAL_ACTION_COMMAND;
use crate::tools::approval::action_type::ApprovalAction;
use crate::tools::context::ToolContext;
use crate::tools::tool::Tool;

/// 확인 요청 동작 단위. 도구 이름·동작 단위 키·로케일 문구·명령 문자열·작업 디렉터리를 묶음.
pub fn command_action(
    tool_name: &str,
    action_key: &str,
    command: &str,
    working_dir: &str,
) -> ApprovalAction {
    ApprovalAction {
        description: APPROVAL_ACTION_COMMAND.to_owned(),
        action_key: action_key.to_owned(),
        tool_name: tool_name.to_owned(),
        command: command.to_owned(),
        working_dir: working_dir.to_owned(),
    }
}

/// 도구 실행 확인 요청 동작 단위. 도구 이름·동작 단위 키·명령 문자열·작업 디렉터리를 인자에서 읽어 만듦.
pub(super) fn approval_action(
    tool: &dyn Tool,
    arguments: &Value,
    context: &ToolContext<'_>,
) -> ApprovalAction {
    let tool_name = tool.name().to_owned();
    let action_key = action_key_of(&tool_name, tool.executes_writes(), arguments);
    let (command, working_dir) = command_fields(tool, arguments, context);
    command_action(&tool_name, &action_key, &command, &working_dir)
}

/// 규칙 매칭용 동작 단위 영문 고정 키. 도구 이름과 쓰기 판정·인자에서 정함.
fn action_key_of(tool_name: &str, writes: bool, arguments: &Value) -> String {
    if writes {
        write_action_key(tool_name, arguments)
    } else {
        RULE_ACTION_COMMAND.to_owned()
    }
}

/// 쓰기 판정 도구의 동작 단위 키. `write_file`은 쓰기, `edit_file`은 수정,
/// 그 밖의 쓰기 판정 도구(시험 도구 등)는 인자 `command`로 명령 실행·파일 쓰기·파일 수정을 나눔.
fn write_action_key(tool_name: &str, arguments: &Value) -> String {
    match tool_name {
        RUN_COMMAND_TOOL_NAME => RULE_ACTION_COMMAND.to_owned(),
        WRITE_FILE_TOOL_NAME => RULE_ACTION_WRITE.to_owned(),
        EDIT_FILE_TOOL_NAME => RULE_ACTION_EDIT.to_owned(),
        _ => generic_write_key(arguments),
    }
}

/// 인자 없는 쓰기 판정 도구의 동작 단위 키. 파일 수정으로 봄(인자 `command` 유무로 명령과 구분).
fn generic_write_key(arguments: &Value) -> String {
    let has_command = arguments
        .get(COMMAND_KEY)
        .and_then(Value::as_str)
        .is_some_and(|command| !command.is_empty());
    if has_command {
        RULE_ACTION_COMMAND.to_owned()
    } else {
        RULE_ACTION_EDIT.to_owned()
    }
}

/// 명령 문자열·작업 디렉터리. 인자가 없으면 도구 설명과 컨텍스트 작업 폴더.
fn command_fields(
    tool: &dyn Tool,
    arguments: &Value,
    context: &ToolContext<'_>,
) -> (String, String) {
    let command = arguments
        .get(COMMAND_KEY)
        .and_then(Value::as_str)
        .unwrap_or_else(|| tool.description())
        .to_owned();
    let working_dir = arguments
        .get(WORKING_DIR_KEY)
        .and_then(Value::as_str)
        .filter(|raw| !raw.is_empty())
        .map(|raw| context.working_dir.join(raw).display().to_string())
        .unwrap_or_else(|| context.working_dir.display().to_string());
    (command, working_dir)
}
