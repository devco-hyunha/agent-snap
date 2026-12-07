//! 확인 요청 동작 단위 조립. 명령 문자열·작업 디렉터리를 인자에서 읽어 동작 단위로 만듦.
//!
//! 인자가 없으면 도구 설명과 컨텍스트 작업 폴더로 채움.

use serde_json::Value;

use crate::consts::arguments::COMMAND_KEY;
use crate::consts::arguments::WORKING_DIR_KEY;
use crate::locale::run::APPROVAL_ACTION_COMMAND;
use crate::tools::approval::action_type::ApprovalAction;
use crate::tools::context::ToolContext;
use crate::tools::tool::Tool;

/// 명령 실행 확인 요청 동작 단위. 명령 문자열과 작업 디렉터리를 그대로 밝힘.
pub fn command_action(command: &str, working_dir: &str) -> ApprovalAction {
    ApprovalAction {
        description: APPROVAL_ACTION_COMMAND.to_owned(),
        command: command.to_owned(),
        working_dir: working_dir.to_owned(),
    }
}

/// 확인 요청 동작 단위. 명령 문자열과 작업 디렉터리를 그대로 밝힘.
pub(super) fn approval_action(
    tool: &dyn Tool,
    arguments: &Value,
    context: &ToolContext<'_>,
) -> ApprovalAction {
    let (command, working_dir) = command_fields(tool, arguments, context);
    command_action(&command, &working_dir)
}

/// 명령 문자열·작업 디렉터리. 인자가 없으면 도구 설명과 컨텍스트 작업 폴더를 밝힘.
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
