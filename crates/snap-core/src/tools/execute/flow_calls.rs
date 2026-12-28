//! 스크립트 실행 중 발생한 도구 호출 기록 칸. 같은 워커 흐름에서만 채우고 거둠.

use std::cell::RefCell;

use crate::tools::execute::types::ScriptCall;
use crate::tools::execute::types::ScriptOutcome;

thread_local! {
    /// 워커 스레드가 쌓는 스크립트 안 도구 호출 목록. 워커가 끝나기 전에 읽음.
    static CALLS: RefCell<Vec<ScriptCall>> = const { RefCell::new(Vec::new()) };
}

/// 흐름 칸에 도구 호출 하나를 쌓음. 흐름이 끝나기 전에 같은 워커가 읽음.
pub(super) fn record_call(name: &str, text: &str) {
    CALLS.with(|calls| {
        if let Ok(mut calls) = calls.try_borrow_mut() {
            calls.push(ScriptCall {
                name: name.to_owned(),
                text: text.to_owned(),
            });
        }
    });
}

/// 흐름 칸의 호출 목록을 읽어서 비움. 같은 워커 흐름에서만 읽음.
fn take_calls() -> Vec<ScriptCall> {
    CALLS.with(|calls| {
        calls
            .try_borrow_mut()
            .map(|mut calls| calls.drain(..).collect())
            .unwrap_or_default()
    })
}

/// 워커가 결과를 만들 때 호출 목록을 같은 흐름에서 함께 거둠.
pub(super) fn wrap(outcome: ScriptOutcome) -> (ScriptOutcome, Vec<ScriptCall>) {
    (outcome, take_calls())
}
