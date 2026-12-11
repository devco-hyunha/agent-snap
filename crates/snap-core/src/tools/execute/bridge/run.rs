//! 스크립트 워커 안의 도구 호출 실행. 승인 판정·대기도 워커 런타임 안에서 비동기로 돌림.
//!
//! 승인 대기는 블록킹 대기가 아니라 `approval_of`의 `Send` future.
//! 스크립트 워커에는 런타임이 없으므로 새 스레드에서 런타임 하나를 만들어 그 future를 돌림.
//! 승인 대상이 아닌 도구는 승인 판정 없이 실행만 이 런타임으로 넘김.

use std::sync::mpsc;

use crate::locale::execute::EXECUTE_APPROVAL_TOOL_MISSING;
use crate::locale::execute::EXECUTE_RUNNER_REPLY_FAILED;
use crate::locale::execute::EXECUTE_RUNNER_THREAD_FAILED;
use crate::tools::ToolContext;
use crate::tools::ToolOutcome;
use crate::tools::ToolRegistry;
use crate::tools::approval_of;
use crate::tools::execute::engine::ToolCall;
use crate::tools::execute::gate;
use crate::tools::failure;

/// 쓰기 판정 도구 호출 하나를 워커 런타임으로 넘김. 승인 판정·대기도 그 안에서 감.
///
/// 실패 사유 세 가지(스레드 기동·결과 회수·등록 목록 없음)를 문구를 나눠 받음.
pub(crate) fn approved_call(
    registry: &ToolRegistry,
    context: &ToolContext<'_>,
    call: &ToolCall,
) -> ToolOutcome {
    let job = Job {
        name: call.name.clone(),
        arguments: call.arguments.clone(),
    };
    let (sender, receiver) = mpsc::channel();
    // 등록 목록·컨텍스트는 `thread::scope`가 워커의 `Send`를 검사하므로 빌린 참조로 넘김.
    std::thread::scope(|scope| {
        let spawned = std::thread::Builder::new()
            .spawn_scoped(scope, move || run_job(job, registry, context, sender));
        if spawned.is_err() {
            // 스레드를 띄우지 못하면 결과가 오지 않으므로 회수를 기다리지 않음.
            return failure(EXECUTE_RUNNER_THREAD_FAILED.to_owned());
        }
        // 회수 실패는 워커가 죽거나 결과를 안 보낸 뜻이므로 원인 문장을 남김.
        receiver
            .recv()
            .unwrap_or_else(|error| failure(format!("{EXECUTE_RUNNER_REPLY_FAILED}: {error}")))
    })
}

/// 워커 스레드가 돌리는 호출 묶음. 이름과 인자 값 사본만 담음.
struct Job {
    name: String,
    arguments: serde_json::Value,
}

/// 워커 스레드 한가운데. 런타임 하나로 승인 판정·대기·실행을 차례로 돌림.
fn run_job(
    job: Job,
    registry: &ToolRegistry,
    context: &ToolContext<'_>,
    sender: mpsc::Sender<ToolOutcome>,
) {
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        let _ = sender.send(failure(EXECUTE_RUNNER_THREAD_FAILED.to_owned()));
        return;
    };
    let outcome = runtime.block_on(approve_then_run(registry, context, &job));
    // 회수 실패는 호출자가 이미 끝났다는 뜻이므로 조용히 넘김.
    let _ = sender.send(outcome);
}

/// 승인 게이트를 먼저 통과하고 통과할 때만 도구를 부름.
async fn approve_then_run(
    registry: &ToolRegistry,
    context: &ToolContext<'_>,
    job: &Job,
) -> ToolOutcome {
    let Some(tool) = registry.find(&job.name) else {
        return failure(EXECUTE_APPROVAL_TOOL_MISSING.to_owned());
    };
    let outcome = approval_of(tool, &job.arguments, context).await;
    if !outcome.approval.is_allowed() {
        return gate::rejection(&outcome, &job.name);
    }
    tool.execute(context, &job.arguments).await
}

/// 읽기 전용 도구(쓰기 판정 거짓) 실행을 워커 스레드 런타임으로 넘김.
///
/// 승인 대기가 없어 승인 게이트는 타지 않으나, 스크립트 워커에는 런타임이 없으므로
/// 새 스레드에서 런타임 하나를 만들어 도구 실행 future를 돌림.
pub(crate) fn run_tool(
    tool: &dyn crate::tools::Tool,
    context: &ToolContext<'_>,
    call: &ToolCall,
) -> ToolOutcome {
    let (sender, receiver) = mpsc::channel();
    std::thread::scope(|scope| {
        let spawned = std::thread::Builder::new().spawn_scoped(scope, move || {
            let outcome = run_read_only(tool, context, call);
            // 회수 실패는 호출자가 이미 끝났다는 뜻이므로 조용히 넘김.
            let _ = sender.send(outcome);
        });
        if spawned.is_err() {
            return failure(EXECUTE_RUNNER_THREAD_FAILED.to_owned());
        }
        receiver
            .recv()
            .unwrap_or_else(|error| failure(format!("{EXECUTE_RUNNER_REPLY_FAILED}: {error}")))
    })
}

/// 워커 스레드 한가운데. 런타임 하나로 읽기 전용 도구 실행을 돌림.
fn run_read_only(
    tool: &dyn crate::tools::Tool,
    context: &ToolContext<'_>,
    call: &ToolCall,
) -> ToolOutcome {
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return failure(EXECUTE_RUNNER_THREAD_FAILED.to_owned());
    };
    runtime.block_on(tool.execute(context, &call.arguments))
}
