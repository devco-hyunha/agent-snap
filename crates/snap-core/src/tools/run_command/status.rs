//! `run_command` 상태 표시·인자 읽기 헬퍼.

use serde_json::Value;

use crate::consts::arguments::COMMAND_KEY;
use crate::locale::run::RUN_COMMAND_EXPIRED;
use crate::locale::run::RUN_COMMAND_STATUS_MARK;
use crate::tools::ToolOutcome;
use crate::tools::support::texts::empty_argument_failure;
use crate::tools::support::texts::missing_argument_failure;

/// 종료 코드·기한 초과를 상태 표시 한 줄로 만듦.
pub(super) fn status_text(exit_code: Option<i32>, has_expired: bool) -> String {
    let code = exit_code.unwrap_or_default();
    let state = if has_expired {
        RUN_COMMAND_EXPIRED
    } else {
        RUN_COMMAND_STATUS_MARK
    };
    format!("\n{state}: {code}")
}

/// `command` 인자 문자열. 없거나 비면 없음.
pub(super) fn read_command(arguments: &Value) -> Option<&str> {
    arguments
        .get(COMMAND_KEY)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|command| !command.is_empty())
}

/// `command` 인자 실패 결과. 결손·빈 값을 구별함.
pub(super) fn read_command_failure(arguments: &Value) -> ToolOutcome {
    if arguments.get(COMMAND_KEY).is_some() {
        return empty_argument_failure(COMMAND_KEY);
    }
    missing_argument_failure(COMMAND_KEY)
}
