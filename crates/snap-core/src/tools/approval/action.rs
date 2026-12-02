//! 승인 요청 문구 조립. 도구 이름이 아니라 동작 단위로 밝힘.
//! 명령 문자열·작업 디렉터리는 원문 그대로 붙임.

use crate::locale::run::APPROVAL_ACTION_COMMAND;
use crate::locale::run::APPROVAL_ACTION_STDIN;
use crate::tools::approval::action_type::ApprovalAction;

/// 명령 실행 확인 요청 동작 단위. 명령 문자열과 작업 디렉터리를 그대로 밝힘.
pub fn command_action(command: &str, working_dir: &str, needs_stdin: bool) -> ApprovalAction {
    ApprovalAction {
        description: action_description(needs_stdin),
        command: command.to_owned(),
        working_dir: working_dir.to_owned(),
    }
}

/// 동작 단위 설명. stdin 쓰기가 있으면 그 문구를 함께 밝힘.
fn action_description(needs_stdin: bool) -> String {
    if needs_stdin {
        return format!("{APPROVAL_ACTION_COMMAND} · {APPROVAL_ACTION_STDIN}");
    }
    APPROVAL_ACTION_COMMAND.to_owned()
}
