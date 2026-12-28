//! `execute` 엔진 실행 로직. 워커 기동·한도 설정·평가를 한곳에서 돌림.
//! JS 브리지 등록은 `engine_bridge`, 멈춤 사유 분류는 `engine_stop`이 맡음.
//! sync `Runtime`을 `thread::scope` 워커 스레드 하나에서 돌리고(`Send` 검사로 등록 목록·컨텍스트는 스택 빌린 참조 그대로 전달), JS 창구가 없어(0.15) 스택 주소만 흐름 칸에 넣음(칸 채움·비움·가드는 `flow` 정본). 스택은 워커 종료 전까지 살아 있고 종료 전 가드가 비우며, 호출 기록은 워커 흐름 전용 칸에 쌓고 같은 워커가 결과와 함께 거둠. 시간 상한은 `set_interrupt_handler`로 설정.
use std::time::Instant;

use rquickjs::CatchResultExt;
use rquickjs::CaughtError;
use rquickjs::Context;
use rquickjs::Ctx;
use rquickjs::Runtime;

use crate::locale::execute::EXECUTE_ENGINE_FAILED;
use crate::locale::execute::EXECUTE_TIME_EXCEEDED;
use crate::tools::ToolContext;
use crate::tools::ToolRegistry;
use crate::tools::execute::engine_bridge::register_tool_call;
use crate::tools::execute::engine_stop::stop_reason;
use crate::tools::execute::flow;
use crate::tools::execute::limits::ScriptLimits;
pub use crate::tools::execute::types::ScriptCall;
pub use crate::tools::execute::types::ScriptOutcome;
pub use crate::tools::execute::types::ToolCall;

/// 스크립트를 한 번 실행함. 최종 값 한 줄과 스크립트 안 도구 호출 목록을 함께 반환함.
/// `ToolRegistry`·`ToolContext`는 `thread::scope`가 `Send`를 검사하는 빌린 참조로 워커에 넘김.
pub fn run_script(
    registry: &ToolRegistry,
    context: &ToolContext<'_>,
    limits: ScriptLimits,
    source: &str,
) -> (ScriptOutcome, Vec<ScriptCall>) {
    let source = source.to_owned();
    std::thread::scope(|scope| {
        let Ok(worker) = std::thread::Builder::new().spawn_scoped(scope, move || {
            let outcome = run_in_worker(&source, registry, context, limits);
            // 호출 기록 칸은 워커 흐름에만 있으므로 같은 워커가 거둠.
            flow::wrap(outcome)
        }) else {
            return (
                ScriptOutcome::Stopped {
                    reason: EXECUTE_ENGINE_FAILED.to_owned(),
                },
                Vec::new(),
            );
        };
        match worker.join() {
            Ok(result) => result,
            Err(_) => (
                ScriptOutcome::Stopped {
                    reason: EXECUTE_ENGINE_FAILED.to_owned(),
                },
                Vec::new(),
            ),
        }
    })
}

/// 워커 스레드 한가운데. 엔진 기동·한도 설정·등록·평가를 같은 스레드에서 함.
fn run_in_worker(
    source: &str,
    registry: &ToolRegistry,
    context: &ToolContext<'_>,
    limits: ScriptLimits,
) -> ScriptOutcome {
    let started = Instant::now();

    let Ok(runtime) = Runtime::new() else {
        return ScriptOutcome::Stopped {
            reason: EXECUTE_ENGINE_FAILED.to_owned(),
        };
    };
    runtime.set_memory_limit(limits.memory_bytes);
    runtime.set_max_stack_size(limits.stack_bytes);

    let limit = limits.timeout();
    let interrupt = Box::new(move || started.elapsed() >= limit);
    runtime.set_interrupt_handler(Some(interrupt));

    let Ok(entered) = Context::full(&runtime) else {
        return ScriptOutcome::Stopped {
            reason: EXECUTE_ENGINE_FAILED.to_owned(),
        };
    };

    let outcome = entered.with(|ctx| {
        flow::with_flow(registry, context, || {
            if register_tool_call(&ctx).is_none() {
                return ScriptOutcome::Stopped {
                    reason: EXECUTE_ENGINE_FAILED.to_owned(),
                };
            }
            evaluate(&ctx, source)
        })
    });

    if started.elapsed() >= limit {
        return ScriptOutcome::Stopped {
            reason: EXECUTE_TIME_EXCEEDED.to_owned(),
        };
    }
    outcome
}

/// 스크립트를 평가해 최종 값 한 줄 결과를 만듦. 오류는 한도 초과·구문 오류 한 줄로 바꿈.
fn evaluate<'js>(ctx: &Ctx<'js>, source: &str) -> ScriptOutcome {
    let eval = ctx.eval::<String, _>(source).catch(ctx);
    match eval {
        Ok(summary) => ScriptOutcome::Done { summary },
        Err(CaughtError::Exception(exception)) => {
            let message = exception.message().unwrap_or_default();
            ScriptOutcome::Stopped {
                reason: stop_reason(&message),
            }
        }
        Err(CaughtError::Error(error)) => ScriptOutcome::Stopped {
            reason: stop_reason(&error.to_string()),
        },
        Err(CaughtError::Value(value)) => {
            // 값 오류는 OS마다 모양 차이가 있어 직접 분류.
            let text = ctx
                .json_stringify(&value)
                .ok()
                .flatten()
                .and_then(|s| s.to_string().ok())
                .unwrap_or_else(|| value.type_name().to_owned());
            ScriptOutcome::Stopped {
                reason: stop_reason(&text),
            }
        }
    }
}
