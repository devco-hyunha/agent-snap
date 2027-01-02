//! `run_command` 도구. 셸 스폰 OS 분기는 `tools::spawn`이 맡음.
//!
//! 표준 출력·표준 오류는 합쳐서 읽고, 잘림 표시는 `truncate_outcome`을 씀.
//! 승인은 `tools::approval`의 승인 판별이 먼저 처리하고, 이 도구는 실행만 맡음.
//! `working_dir`은 `guarded_root` 정본으로 경계를 검사하고, 자식 표준 입력은 닫힌 채로 둠.
//! 루프 취소는 실행 대기 중에도 들어와 트리 종료를 부름.
//! 백그라운드 전환은 조건 3종일 때만 `switch`가 등록.

mod boundary;
mod switch;

use std::time::Duration;

use serde_json::Value;
use serde_json::json;

use crate::consts::search::SEARCH_MAX_OUTPUT_CHARS;
use crate::locale::run::RUN_COMMAND_CANCELLED;
use crate::locale::run::RUN_COMMAND_EXPIRED;
use crate::locale::run::RUN_COMMAND_FAILED;
use crate::locale::run::RUN_COMMAND_KILL_FAILED;
use crate::locale::run::RUN_COMMAND_SCHEMA_BACKGROUND;
use crate::locale::run::RUN_COMMAND_SCHEMA_COMMAND;
use crate::locale::run::RUN_COMMAND_SCHEMA_WORKING_DIR;
use crate::locale::run::RUN_COMMAND_STATUS_MARK;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::background::BackgroundRequest;
use crate::tools::failure;
use crate::tools::spawn::PipedStreams;
use crate::tools::spawn::collect_output;
use crate::tools::spawn::spawn_command;
use crate::tools::success;
use crate::tools::support::arguments::read_command;
use crate::tools::support::arguments::read_command_failure;
use crate::tools::truncate_outcome;

use boundary::guarded_working_dir;

/// 종료 코드·기한 초과·중단을 상태 표시 한 줄로 만듦.
fn status_text(exit_code: Option<i32>, has_expired: bool, is_cancelled: bool) -> String {
    let code = exit_code.unwrap_or_default();
    let state = if is_cancelled {
        RUN_COMMAND_CANCELLED
    } else if has_expired {
        RUN_COMMAND_EXPIRED
    } else {
        RUN_COMMAND_STATUS_MARK
    };
    format!("\n{state}: {code}")
}

/// `run_command` 도구. 트레이트 구현 하나당 파일 하나 규칙을 따름.
pub struct RunCommand;

#[async_trait::async_trait]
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
                "background": {"type": "boolean", "description": RUN_COMMAND_SCHEMA_BACKGROUND},
            },
            "required": ["command"],
        })
    }

    fn executes_writes(&self) -> bool {
        true
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }

    async fn execute(&self, context: &ToolContext<'_>, arguments: &Value) -> ToolOutcome {
        let Some(command) = read_command(arguments) else {
            return read_command_failure(arguments);
        };
        let working_dir = match guarded_working_dir(context, arguments) {
            Ok(path) => path,
            Err(outcome) => return outcome,
        };
        let deadline = Duration::from_secs(context.config.agent.run_command_deadline);
        let Ok(mut spawned) = spawn_command(command, &working_dir) else {
            return failure(format!("{RUN_COMMAND_FAILED}: {command}"));
        };
        let streams = PipedStreams::take(&mut spawned);
        let cancel = context.cancel.clone();
        let Ok(Ok(report)) = tokio::task::spawn_blocking(move || {
            collect_output(spawned, streams, deadline, &cancel)
        })
        .await
        else {
            return failure(RUN_COMMAND_KILL_FAILED.to_owned());
        };
        let background = switch::background_flag(arguments);
        let request = BackgroundRequest {
            predicted_over_deadline: report.has_expired,
            explicit_background: background,
            // 사용자 지시 칸은 도구 인자에는 없음. 지시 경로(다른 도구에서의 지시)가 채움.
            user_directive: false,
        };
        // 목록에 넣을 명령 식별 재료는 위에서 읽은 `command` 인자.
        if let Some(outcome) = switch::transition(
            context,
            report.spawned,
            report.has_expired,
            report.is_cancelled,
            &request,
            command,
        ) {
            return outcome;
        }
        let status = status_text(report.exit_code, report.has_expired, report.is_cancelled);
        let content = format!("{}{status}", report.output);
        if report.has_expired || report.is_cancelled {
            return success(content);
        }
        let truncated = truncate_outcome(&content, SEARCH_MAX_OUTPUT_CHARS);
        match report.exit_code {
            Some(0) => truncated,
            _ => failure(truncated.to_string()),
        }
    }
}
