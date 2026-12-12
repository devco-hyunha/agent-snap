//! 워커 흐름 전용 칸 채움·비움·가드. 흐름이 채우고 흐름만 읽음.
#![allow(unsafe_code)]

use std::cell::Cell;
use std::cell::RefCell;

use crate::tools::ToolContext;
use crate::tools::ToolRegistry;
use crate::tools::execute::types::ScriptCall;
use crate::tools::execute::types::ScriptOutcome;

thread_local! {
    /// 워커 스레드가 채우고 워커 스레드가 읽는 등록 목록·컨텍스트 칸.
    static FLOW: FlowSlot = const { FlowSlot::NEW };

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

/// 흐름 칸에서 채운 등록 목록·컨텍스트를 읽음. 흐름 안에서만 읽음.
pub(super) fn read_slot() -> Option<(&'static ToolRegistry, &'static ToolContext<'static>)> {
    FLOW.with(|slot| slot.read())
}

/// 흐름 전용 칸. 흐름이 채우고 흐름이 비움.
struct FlowSlot {
    /// 읽기 전용 등록 목록. 없음은 빈 칸 표시.
    registry: Cell<Option<&'static ToolRegistry>>,

    /// 도구 실행 컨텍스트. 없음은 빈 칸 표시.
    context: Cell<Option<&'static ToolContext<'static>>>,
}

// 워커 스레드 안에서만 만들고 워커 안에서만 읽는 칸이라 스레드 간 공유 대상이 아님.
// `thread_local!` 정적 정합성에 필요함.
unsafe impl Sync for FlowSlot {}

impl FlowSlot {
    /// 빈 칸 상수. `thread_local!`의 `const` 블록에 쓰므로 상수로 둠.
    /// 칸 안 값은 흐름 안에서만 쓰는 셀이라 초기값으로 고정해도 안전함.
    #[allow(clippy::declare_interior_mutable_const)]
    const NEW: Self = Self {
        registry: Cell::new(None),
        context: Cell::new(None),
    };

    /// 흐름이 등록 목록·컨텍스트로 칸을 채움.
    ///
    /// `Running::begin`만 부름. 가드가 사라지기 전에 같은 흐름이 `end`로 비움.
    fn begin(&self, registry: &ToolRegistry, context: &ToolContext<'_>) {
        let registry: &'static ToolRegistry = unsafe { std::mem::transmute(registry) };
        let context: &'static ToolContext<'static> = unsafe { std::mem::transmute(context) };
        self.registry.set(Some(registry));
        self.context.set(Some(context));
    }

    /// 흐름이 칸을 비움.
    fn end(&self) {
        self.registry.set(None);
        self.context.set(None);
    }

    /// 흐름이 채운 칸에서 등록 목록·컨텍스트를 읽음.
    ///
    /// 이 흐름이 채운 주소만 담겨 있고, 읽는 흐름은 채운 흐름과 같음.
    pub(super) fn read(&self) -> Option<(&'static ToolRegistry, &'static ToolContext<'static>)> {
        Some((self.registry.get()?, self.context.get()?))
    }
}

/// 스크립트가 끝나면 흐름 칸을 비우는 가드.
pub(super) struct Running;

impl Running {
    /// 흐름 칸을 채우고 가드를 만듦.
    pub(super) fn begin(registry: &ToolRegistry, context: &ToolContext<'_>) -> Self {
        FLOW.with(|slot| slot.begin(registry, context));
        Self
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        FLOW.with(|slot| slot.end());
    }
}
