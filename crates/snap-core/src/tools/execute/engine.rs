//! `execute` 엔진 실행 로직. 워커 기동·한도 설정·도구 등록·평가를 한곳에서 돌림.
//!
//! 1차는 sync `Runtime` 사용. `futures` 기능은 켜지 않음.
//! `parallel` 기능은 Rust 래퍼(`rquickjs-core`)의 Mutex 래퍼와 `Send`·`Sync` 허용.
//! `Runtime`·`Context`·한도 설정·eval을 `thread::scope` 워커 스레드 하나에서 돌림.
//! `thread::scope`는 워커에 넘기는 값의 `Send`를 검사하므로, 등록 목록·컨텍스트는
//! 스택의 빌린 참조 그대로 워커에 넘김(컴파일러가 넘김을 확인함).
//!
//! JS 함수로 등록하는 값은 `IntoJsFunc`의 `'js` 요구 때문에 스택의 빌린 값을 클로저에 담을 수 없음.
//! rquickjs 0.15에는 JS 함수에 Rust 데이터를 넣어 주는 창구가 없음.
//! 그래서 흐름 칸에 워커가 잡은 스택 주소만 넣고, JS 함수는 부를 때만 그 칸을 읽음.
//! 흐름 칸에는 읽기 전용 등록 목록과 도구 컨텍스트만 담고, 호출 기록 목록은 따로 뗀 칸에 담음.
//! 흐름 칸 채움·비움·가드는 `flow`에 두고, 이 파일은 실행 로직만 맡음.
//!
//! 안전 구역:
//! - 칸에 채우는 주소는 워커 스레드의 클로저가 잡은 스택 값이고,
//!   `thread::scope`는 워커가 끝나기 전까지 그 스택을 살림.
//! - 워커가 칸을 채운 뒤 `evaluate`가 도는 동안에만 칸이 읽히고, 워커가 끝나기 전 가드가 비움.
//! - 스크립트가 끝나면 등록한 JS 함수도 사라져 칸을 읽을 수 없음.
//! - 스크립트 실행은 워커 스레드 하나에서 처음부터 끝까지 돌므로 칸을 섞어 쓸 일이 없음.
//!
//! 호출 기록은 워커 흐름 전용 칸에 쌓고, 같은 워커가 결과와 함께 목록으로 거둠.
//! 흐름 칸은 워커 스레드 안에서만 쓰이므로 잠금이 필요 없음.
//!
//! 시간 상한은 `set_interrupt_handler`로 설정.

use std::time::Instant;

use rquickjs::CatchResultExt;
use rquickjs::CaughtError;
use rquickjs::Context;
use rquickjs::Ctx;
use rquickjs::Function;
use rquickjs::Runtime;
use rquickjs::Value;
use rquickjs::function::IntoJsFunc;
use rquickjs::function::ParamRequirement;
use rquickjs::function::Params;

use crate::locale::execute::EXECUTE_ENGINE_FAILED;
use crate::locale::execute::EXECUTE_MEMORY_EXCEEDED;
use crate::locale::execute::EXECUTE_STACK_EXCEEDED;
use crate::locale::execute::EXECUTE_SYNTAX_FAILED;
use crate::locale::execute::EXECUTE_TIME_EXCEEDED;
use crate::locale::execute::EXECUTE_TOOL_DENIED;
use crate::locale::execute::EXECUTE_VALUE_FAILED;
use crate::tools::ToolContext;
use crate::tools::ToolRegistry;
use crate::tools::execute::allowlist;
use crate::tools::execute::flow;
use crate::tools::execute::json;
use crate::tools::execute::limits::ScriptLimits;
pub use crate::tools::execute::types::ScriptCall;
pub use crate::tools::execute::types::ScriptOutcome;
pub use crate::tools::execute::types::ToolCall;
use crate::tools::failure;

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
        let _running = flow::Running::begin(registry, context);
        if register_tool_call(&ctx).is_none() {
            return ScriptOutcome::Stopped {
                reason: EXECUTE_ENGINE_FAILED.to_owned(),
            };
        }
        evaluate(&ctx, source)
    });

    if started.elapsed() >= limit {
        return ScriptOutcome::Stopped {
            reason: EXECUTE_TIME_EXCEEDED.to_owned(),
        };
    }
    outcome
}

/// 스크립트 안 도구 함수 하나를 등록함. 실패하면 없음.
fn register_tool_call<'js>(ctx: &Ctx<'js>) -> Option<()> {
    let function = Function::new(ctx.clone(), BridgeCall).ok()?;
    ctx.globals()
        .set(allowlist::TOOL_CALL_FUNCTION_NAME, function)
        .ok()
}

/// 흐름 칸으로 허용 도구 호출을 부름. 흐름이 살아 있으면 호출 기록 칸에 남김.
fn dispatch<'js>(ctx: &Ctx<'js>, name: &str, arguments: &Value<'js>) -> String {
    let Some((registry, context)) = flow::read_slot() else {
        return failure(EXECUTE_ENGINE_FAILED.to_owned()).to_string();
    };
    let arguments = json::to_json(ctx, arguments).unwrap_or_default();
    let outcome =
        allowlist::call_tool(registry, context, ToolCall::new(name.to_owned(), arguments));
    let text = outcome.to_string();
    flow::record_call(name, &text);
    text
}

/// 흐름 칸을 쓰는 `call` 본문. 클로저가 빌린 값을 담지 않는 형식이라 JS 등록에 맞음.
struct BridgeCall;

impl<'js> IntoJsFunc<'js, (String, Value<'js>)> for BridgeCall {
    fn param_requirements() -> ParamRequirement {
        ParamRequirement::single().combine(ParamRequirement::optional())
    }

    fn call<'a>(&self, params: Params<'a, 'js>) -> rquickjs::Result<Value<'js>> {
        let ctx = params.ctx().clone();
        let Some(name) = params.arg(0) else {
            let text = failure(EXECUTE_TOOL_DENIED.to_owned()).to_string();
            return rquickjs::String::from_str(ctx.clone(), &text).map(Value::from);
        };
        let name = <String as rquickjs::FromJs<'js>>::from_js(&ctx, name)?;
        let arguments = params
            .arg(1)
            .unwrap_or_else(|| Value::new_null(ctx.clone()));
        let text = dispatch(&ctx, &name, &arguments);
        rquickjs::String::from_str(ctx, &text).map(Value::from)
    }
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

/// 엔진 오류 글자를 한도 초과·구문 오류 사유 한 줄로 바꿈.
fn stop_reason(text: &str) -> String {
    let lower = text.to_lowercase();
    if lower.contains("memory") || lower.contains("out of memory") {
        return EXECUTE_MEMORY_EXCEEDED.to_owned();
    }
    if lower.contains("stack") {
        return EXECUTE_STACK_EXCEEDED.to_owned();
    }
    if lower.contains("syntax") {
        return EXECUTE_SYNTAX_FAILED.to_owned();
    }
    EXECUTE_VALUE_FAILED.to_owned()
}
