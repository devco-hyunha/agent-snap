//! 워커 흐름 전용 칸 채움·비움·가드. 흐름이 채우고 흐름만 읽음.
//! 스크립트 안 도구 호출 기록 칸은 `flow_calls`가 맡음.
#![allow(unsafe_code)]

use std::cell::Cell;

use crate::tools::ToolContext;
use crate::tools::ToolRegistry;
pub(super) use crate::tools::execute::flow_calls::record_call;
pub(super) use crate::tools::execute::flow_calls::wrap;

thread_local! {
    /// 워커 스레드가 채우고 워커 스레드가 읽는 등록 목록·컨텍스트 칸.
    static FLOW: FlowSlot = const { FlowSlot::NEW };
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

impl FlowSlot {
    /// 빈 칸 상수. `thread_local!`의 `const` 블록에 쓰므로 상수로 둠.
    /// 칸 안 값은 흐름 안에서만 쓰는 셀이라 초기값으로 고정해도 안전함.
    #[allow(clippy::declare_interior_mutable_const)]
    const NEW: Self = Self {
        registry: Cell::new(None),
        context: Cell::new(None),
    };

    /// 흐름이 등록 목록·컨텍스트로 칸을 채움.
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
    pub(super) fn read(&self) -> Option<(&'static ToolRegistry, &'static ToolContext<'static>)> {
        Some((self.registry.get()?, self.context.get()?))
    }
}

/// 클로저 스코프 동안만 흐름 칸을 채우고 종료·패닉 시 반드시 비움.
pub(super) fn with_flow<R>(
    registry: &ToolRegistry,
    context: &ToolContext<'_>,
    f: impl FnOnce() -> R,
) -> R {
    let _guard = Running::begin(registry, context);
    f()
}

/// 스크립트가 끝나면 흐름 칸을 비우는 내부 가드.
struct Running;

impl Running {
    /// 흐름 칸을 채우고 가드를 만듦. `with_flow` 내부에서만 사용함.
    fn begin(registry: &ToolRegistry, context: &ToolContext<'_>) -> Self {
        FLOW.with(|slot| slot.begin(registry, context));
        Self
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        FLOW.with(|slot| slot.end());
    }
}
