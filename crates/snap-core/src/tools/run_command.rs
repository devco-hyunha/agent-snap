//! `run_command` 도구. 셸 스폰 OS 분기는 `tools::spawn`이 맡음.
//!
//! 표준 출력·표준 오류는 합쳐서 읽고, 잘림 표시는 `truncate_outcome`을 씀.
//! 승인·승인 기한·취소는 `tools::approval`의 승인 판별이 먼저 처리하고, 이 도구는 실행만 맡음.
//! `stdin` 인자는 표준 입력을 여는 여부 표시로 승인 요청 문구에만 쓰임(표준 입력 자체는 자식에게 그대로 넘어감).

use std::path::PathBuf;
use std::time::Duration;

use serde_json::Value;
use serde_json::json;

use crate::consts::arguments::COMMAND_KEY;
use crate::consts::arguments::WORKING_DIR_KEY;
use crate::consts::search::SEARCH_MAX_OUTPUT_CHARS;
use crate::locale::run::RUN_COMMAND_EXPIRED;
use crate::locale::run::RUN_COMMAND_FAILED;
use crate::locale::run::RUN_COMMAND_SCHEMA_COMMAND;
use crate::locale::run::RUN_COMMAND_SCHEMA_STDIN;
use crate::locale::run::RUN_COMMAND_SCHEMA_WORKING_DIR;
use crate::locale::run::RUN_COMMAND_STATUS_MARK;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::spawn::PipedStreams;
use crate::tools::spawn::collect_output;
use crate::tools::spawn::spawn_command;
use crate::tools::success;
use crate::tools::support::arguments::optional_string;
use crate::tools::support::texts::empty_argument_failure;
use crate::tools::support::texts::missing_argument_failure;
use crate::tools::truncate_outcome;

/// `run_command` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct RunCommand;

impl Tool for RunCommand {
    fn name(&self) -> &str {
        "run_command"
    }

    fn description(&self) -> &str {
        "셸 명령을 작업 폴더에서 실행함. 표준 출력·표준 오류를 합쳐 읽고, 실행 기한이 있음"
    }

    fn schema(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "command": {"type": "string", "description": RUN_COMMAND_SCHEMA_COMMAND},
                "working_dir": {"type": "string", "description": RUN_COMMAND_SCHEMA_WORKING_DIR},
                "stdin": {"type": "boolean", "description": RUN_COMMAND_SCHEMA_STDIN},
            },
            "required": ["command"],
        })
    }

    fn executes_writes(&self) -> bool {
        true
    }

    fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        let Some(command) = read_command(arguments) else {
            return read_command_failure(arguments);
        };
        let working_dir = working_dir_of(context, arguments);
        let deadline = Duration::from_secs(context.config.agent.run_command_deadline);
        let Ok(mut child) = spawn_command(command, &working_dir) else {
            return failure(format!("{RUN_COMMAND_FAILED}: {command}"));
        };
        let streams = PipedStreams::take(&mut child);
        let report = collect_output(child, streams, deadline);
        let status = status_text(report.exit_code, report.has_expired);
        let content = format!("{}{status}", report.output);
        if report.has_expired {
            return success(content);
        }
        let truncated = truncate_outcome(&content, SEARCH_MAX_OUTPUT_CHARS);
        match report.exit_code {
            Some(0) => truncated,
            _ => failure(content),
        }
    }
}

/// 종료 코드·기한 초과를 상태 표시 한 줄로 만듦.
fn status_text(exit_code: Option<i32>, has_expired: bool) -> String {
    let code = exit_code.unwrap_or_default();
    let state = if has_expired {
        RUN_COMMAND_EXPIRED
    } else {
        RUN_COMMAND_STATUS_MARK
    };
    format!("\n{state}: {code}")
}

/// `command` 인자 문자열. 없거나 비면 없음.
fn read_command(arguments: &Value) -> Option<&str> {
    arguments
        .get(COMMAND_KEY)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|command| !command.is_empty())
}

/// `command` 인자 실패 결과. 결손·빈 값을 구별함.
fn read_command_failure(arguments: &Value) -> ToolOutcome {
    if arguments.get(COMMAND_KEY).is_some() {
        return empty_argument_failure(COMMAND_KEY);
    }
    missing_argument_failure(COMMAND_KEY)
}

/// `working_dir` 인자. 없으면 컨텍스트 작업 폴더.
fn working_dir_of(context: &ToolContext<'_>, arguments: &Value) -> PathBuf {
    match optional_string(arguments, WORKING_DIR_KEY) {
        Some(raw) if !raw.is_empty() => context.working_dir.join(raw),
        _ => context.working_dir.to_path_buf(),
    }
}
