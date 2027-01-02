//! 훅 실행 스크립트 엔진. `rquickjs` 재사용 범위만 씀(신규 엔진 도입 금지).
//! 스크립트는 전역 객체 `input`을 읽고 결과 한 줄만 내는 곳. 시간 상한 초과·거부 표식은 그 호출만 거부.

use std::time::Duration;
use std::time::Instant;

use rquickjs::CatchResultExt;
use rquickjs::Context;
use rquickjs::Runtime;

use crate::consts::hooks::HOOK_MEMORY_LIMIT_BYTES;
use crate::consts::hooks::HOOK_RESULT_DENY_MARK;
use crate::consts::hooks::HOOK_STACK_LIMIT_BYTES;
use crate::consts::hooks::HOOK_TIMEOUT_SECONDS;
use crate::locale::hooks::HOOK_ENGINE_FAILED;
use crate::locale::hooks::HOOK_RESULT_REJECTED;
use crate::locale::hooks::HOOK_TIME_EXCEEDED;
use crate::tools::hooks::result::HookDenialKind;
use crate::tools::hooks::result::HookRun;

/// 훅 스크립트 하나를 시간 상한과 함께 실행함.
///
/// `timeout_seconds`가 0이면 상수 기본 상한을 씀. 초과하면 거부(그 호출만 거부).
#[must_use]
pub fn run_hook_script(source: &str, input_json: &str, timeout_seconds: u64) -> HookRun {
    let source = source.to_owned();
    let input_json = input_json.to_owned();
    let limit = Duration::from_secs(nonzero_or_default(timeout_seconds));
    match std::thread::Builder::new()
        .stack_size(HOOK_STACK_LIMIT_BYTES)
        .spawn(move || run_in_worker(&source, &input_json, limit))
    {
        Ok(worker) => match worker.join() {
            Ok(run) => run,
            Err(_) => denied(HOOK_ENGINE_FAILED.as_str(), HookDenialKind::EngineFailure),
        },
        Err(_) => denied(HOOK_ENGINE_FAILED.as_str(), HookDenialKind::EngineFailure),
    }
}

/// 워커 스레드 한가운데. 엔진 기동·한도 설정·평가를 같은 스레드에서 돌림.
fn run_in_worker(source: &str, input_json: &str, limit: Duration) -> HookRun {
    let started = Instant::now();
    let Ok(runtime) = Runtime::new() else {
        return denied(HOOK_ENGINE_FAILED.as_str(), HookDenialKind::EngineFailure);
    };
    runtime.set_memory_limit(HOOK_MEMORY_LIMIT_BYTES);
    runtime.set_max_stack_size(HOOK_STACK_LIMIT_BYTES);
    let interrupt = Box::new(move || started.elapsed() >= limit);
    runtime.set_interrupt_handler(Some(interrupt));

    let Ok(entered) = Context::full(&runtime) else {
        return denied(HOOK_ENGINE_FAILED.as_str(), HookDenialKind::EngineFailure);
    };
    let result = entered.with(|ctx| evaluate(ctx, source, input_json));
    if started.elapsed() >= limit {
        return denied(HOOK_TIME_EXCEEDED.as_str(), HookDenialKind::Timeout);
    }
    result
}

/// 스크립트를 평가해 결과 한 줄을 만듦. 결과 본문이 거부 표식과 같으면 거부로 바꿈.
/// 입력은 전역 변수 `input`에 JSON 문자열로 놓고, 스크립트가 `JSON.parse(input)`으로 읽음.
fn evaluate(ctx: rquickjs::Ctx<'_>, source: &str, input_json: &str) -> HookRun {
    let ctx = &ctx;
    let Ok(_) = rquickjs::String::from_str(ctx.clone(), input_json)
        .and_then(|text| ctx.globals().set("input", text))
    else {
        return denied(HOOK_ENGINE_FAILED.as_str(), HookDenialKind::EngineFailure);
    };
    match ctx.eval::<String, _>(source).catch(ctx) {
        Ok(summary) if summary.trim() == HOOK_RESULT_DENY_MARK => {
            denied(HOOK_RESULT_REJECTED.as_str(), HookDenialKind::ScriptDeny)
        }
        Ok(summary) => HookRun::Passed { summary },
        Err(_) => denied(HOOK_ENGINE_FAILED.as_str(), HookDenialKind::EngineFailure),
    }
}

/// 0이면 상수 기본 상한 초를 씀.
const fn nonzero_or_default(seconds: u64) -> u64 {
    if seconds == 0 {
        HOOK_TIMEOUT_SECONDS
    } else {
        seconds
    }
}

/// 엔진 실패·타임아웃·표식 거부 한 줄 만들기 창구. 문구와 종류를 함께 담음.
fn denied(reason: &'static str, kind: HookDenialKind) -> HookRun {
    HookRun::Denied {
        reason: reason.to_owned(),
        kind,
    }
}
