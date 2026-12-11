//! 검증 명령 실행 경로. 규칙 테이블 판정을 먼저 지나고 셸 스폰 창구로 실행함.
//! 승인 결합은 동기 판정(`RuleApprover`)만 씀. 단발 실행은 확인 창구가 없어 `ask`는 거부.

use std::path::Path;
use std::time::Duration;

use tokio_util::sync::CancellationToken;

use crate::consts::rules::RULE_ACTION_COMMAND;
use crate::consts::tools::RUN_COMMAND_TOOL_NAME;
use crate::locale::run::RUN_VERIFY_FAILED;
use crate::locale::run::RUN_VERIFY_KILL_FAILED;
use crate::locale::run::RUN_VERIFY_REJECTED;
use crate::locale::run::RUN_VERIFY_SPAWN_FAILED;
use crate::locale::run::RUN_VERIFY_SUCCESS;
use crate::run::context::RejectAll;
use crate::run::verdict::VerifyOutcome;
use crate::tools::Approver;
use crate::tools::RuleApprover;
use crate::tools::RuleRow;
use crate::tools::command_action;
use crate::tools::spawn::PipedStreams;
use crate::tools::spawn::collect_output;
use crate::tools::spawn::spawn_command;

/// 검증 명령 원문·작업 폴더·규칙 테이블·실행 기한으로 검증 실행 한 번.
pub fn run_verify(
    command: &str,
    working_dir: &Path,
    rules: &[RuleRow],
    deadline: Duration,
) -> VerifyOutcome {
    if !allowed_by_rules(command, working_dir, rules) {
        return rejected();
    }
    spawn_and_run(command, working_dir, deadline)
}

/// 규칙 테이블 판정 한 번. `allow`일 때만 참(거부·확인 요청 모두 참이 아님).
/// 매칭 축은 단발 실행 경로와 같은 축: `action` 열은 동작 단위 영문 고정 키, `resource` 열은 도구 이름.
fn allowed_by_rules(command: &str, working_dir: &Path, rules: &[RuleRow]) -> bool {
    let action = command_action(
        RUN_COMMAND_TOOL_NAME,
        RULE_ACTION_COMMAND,
        command,
        &working_dir.display().to_string(),
    );
    let approver = RuleApprover::new(rules, &RejectAll);
    approver
        .approve(&action.tool_name, &action.action_key)
        .is_allowed()
}

/// 규칙 통과 뒤 검증 명령 실행. 종료 코드 0이면 성공.
fn spawn_and_run(command: &str, working_dir: &Path, deadline: Duration) -> VerifyOutcome {
    let Ok(mut spawned) = spawn_command(command, working_dir) else {
        return VerifyOutcome {
            success: false,
            output: RUN_VERIFY_SPAWN_FAILED.to_owned(),
        };
    };
    let streams = PipedStreams::take(&mut spawned);
    let Ok(report) = collect_output(spawned, streams, deadline, &CancellationToken::new()) else {
        return VerifyOutcome {
            success: false,
            output: RUN_VERIFY_KILL_FAILED.to_owned(),
        };
    };
    let success = report.exit_code == Some(0);
    let mark = if success {
        RUN_VERIFY_SUCCESS
    } else {
        RUN_VERIFY_FAILED
    };
    let code = report.exit_code.unwrap_or_default();
    VerifyOutcome {
        success,
        output: format!("{mark} {code}\n{}", report.output),
    }
}

/// 규칙 판정 거부 결과. 실행하지 않고 거부 이유만 담음.
fn rejected() -> VerifyOutcome {
    VerifyOutcome {
        success: false,
        output: RUN_VERIFY_REJECTED.to_owned(),
    }
}
