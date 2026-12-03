//! `run_command` 도구. 셸 스폰 OS 분기는 `tools::spawn`이 맡음.
//!
//! 표준 출력·표준 오류는 합쳐서 읽고, 잘림 표시는 `truncate_outcome`을 씀.
//! 승인·승인 기한·취소는 `tools::approval`의 승인 판별이 먼저 처리하고, 이 도구는 실행만 맡음.
//! `working_dir`은 `guarded_root` 정본으로 경계를 검사하고, 자식 표준 입력은 닫힌 채로 둠.

mod boundary;
mod status;

use std::time::Duration;

use serde_json::Value;
use serde_json::json;

use crate::consts::search::SEARCH_MAX_OUTPUT_CHARS;
use crate::locale::run::RUN_COMMAND_FAILED;
use crate::locale::run::RUN_COMMAND_SCHEMA_COMMAND;
use crate::locale::run::RUN_COMMAND_SCHEMA_WORKING_DIR;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::spawn::PipedStreams;
use crate::tools::spawn::collect_output;
use crate::tools::spawn::spawn_command;
use crate::tools::success;
use crate::tools::truncate_outcome;

use boundary::guarded_working_dir;
use status::read_command;
use status::read_command_failure;
use status::status_text;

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
        let working_dir = match guarded_working_dir(context, arguments) {
            Ok(path) => path,
            Err(outcome) => return outcome,
        };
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
