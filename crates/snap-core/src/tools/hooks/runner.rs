//! 이벤트 훅 실행 본문. 승인 게이트 뒤 훅을 순서대로 돌리고 결과 기록을 만듦.
//! 승인 거부는 그 훅만 거부하고 다음 훅·루프는 계속됨. 승인 판정은 이벤트당 한 번만 해 모든 훅에 실음.

use serde_json::Value;

use crate::consts::hooks::HOOK_EVENT_POST_TOOL_USE;
use crate::consts::hooks::HOOK_EVENT_PRE_TOOL_USE;
use crate::consts::hooks::HOOK_EVENT_SESSION_END;
use crate::consts::hooks::HOOK_EVENT_SESSION_START;
use crate::consts::hooks::HOOK_EVENT_STOP;
use crate::consts::hooks::HOOK_EVENT_USER_PROMPT_SUBMIT;
use crate::locale::hooks::HOOK_INPUT_SERIALIZATION_FAILED;
use crate::tools::ToolContext;
use crate::tools::hooks::decl::HookDecl;
use crate::tools::hooks::decl::HookEntry;
use crate::tools::hooks::gate::gate_reject_text;
use crate::tools::hooks::gate::hook_approved;
use crate::tools::hooks::input::hook_input;
use crate::tools::hooks::result::HookDenialKind;
use crate::tools::hooks::result::HookOutcomeRecord;
use crate::tools::hooks::result::HookRun;
use crate::tools::hooks::script::run_hook_script;
use crate::tools::hooks::table::handler_for;
use crate::tools::hooks::verdict::HookGateVerdict;

/// 실행에 실은 훅 선언 목록과 재시도 사슬 플래그. 호출 경로가 매 호출마다 만듦.
pub struct HookRunContext {
    /// 이벤트 이름→선언 목록 매핑. 선언 순서를 보존한 쌍 목록.
    decls: Vec<(&'static str, HookDecl)>,

    /// 이미 재시도 사슬로 실행 중인지 플래그. 제품 경로는 항상 거짓.
    pub retry_chain_active: bool,
}

impl HookRunContext {
    /// 선언 목록과 플래그로 실행 컨텍스트를 만듦.
    pub fn new(decls: Vec<HookDecl>, retry_chain_active: bool) -> Self {
        let decls = decls
            .into_iter()
            .filter_map(|decl| {
                let event = static_event(&decl.event)?;
                Some((event, decl))
            })
            .collect();
        Self {
            decls,
            retry_chain_active,
        }
    }

    /// 프로젝트 규칙(AGENTS.md 자리)에서 훅 선언을 읽어 만듦.
    /// 감시-교정 재시도 사슬 활성 여부를 컨텍스트에서 읽어 `retry_chain_active`에 반영.
    pub fn from_rules(context: &ToolContext<'_>) -> Self {
        let read = crate::agent::read_project_rules(context.working_dir);
        let decls = crate::tools::hooks_from_rules(&read);
        let retry_active = context
            .monitor_state()
            .is_some_and(|state| state.break_flag.raised() || state.limit.raised());
        Self::new(decls, retry_active)
    }

    /// 이벤트 이름으로 걸린 선언 찾기.
    #[must_use]
    pub fn decl_for(&self, event: &str) -> Option<&HookDecl> {
        self.decls
            .iter()
            .find(|(name, _)| *name == event)
            .map(|(_, decl)| decl)
    }
}

/// 이벤트 이름으로 걸린 훅들을 실행. 승인 게이트는 이벤트당 한 번.
async fn run_event_hooks(
    decl: &HookDecl,
    tool: &str,
    inputs: &Value,
    retry_chain_active: bool,
    context: &ToolContext<'_>,
) -> Vec<HookOutcomeRecord> {
    let verdict = hook_approved(context).await;
    let mut records = Vec::new();
    for hook in &decl.hooks {
        records.push(HookOutcomeRecord {
            event: decl.event.clone(),
            run: run_one(decl, hook, tool, inputs, retry_chain_active, &verdict).await,
        });
    }
    records
}

/// 이벤트 훅을 실행하고 거부 결과를 합쳐 모델에 돌려줄 한 줄을 만듦.
/// 통과면 빈 문자열.
pub async fn run_hooks_for(
    event: &str,
    call: &HookRunContext,
    tool: &str,
    inputs: &Value,
    context: &ToolContext<'_>,
) -> Vec<HookOutcomeRecord> {
    let Some(decl) = call.decl_for(event) else {
        return Vec::new();
    };
    if handler_for(event).is_none() {
        return Vec::new();
    }
    // 재시도 사슬 실행 중 Stop 훅이 다시 돌면 무한 재귀가 발생하므로 차단.
    if call.retry_chain_active && event == HOOK_EVENT_STOP {
        return Vec::new();
    }
    run_event_hooks(decl, tool, inputs, call.retry_chain_active, context).await
}

/// 훅 하나를 승인 판정 결과와 함께 실행.
async fn run_one(
    decl: &HookDecl,
    hook: &HookEntry,
    tool: &str,
    inputs: &Value,
    retry_chain_active: bool,
    verdict: &HookGateVerdict,
) -> HookRun {
    if !verdict.allowed {
        return blocked(&decl.event, verdict.reason, HookDenialKind::Approval);
    }
    run_script_stage(
        &decl.event,
        hook,
        tool,
        inputs,
        retry_chain_active,
        Some(verdict.reason),
    )
}

/// 승인 통과 뒤 스크립트 단계를 돌림. 입력 JSON 직렬화 실패는 거부로 냄.
fn run_script_stage(
    event: &str,
    hook: &HookEntry,
    tool: &str,
    inputs: &Value,
    retry_chain_active: bool,
    approval_reason: Option<&str>,
) -> HookRun {
    let input = hook_input(event, tool, inputs, retry_chain_active, approval_reason);
    let Ok(text) = serde_json::to_string(&input) else {
        return blocked(
            event,
            HOOK_INPUT_SERIALIZATION_FAILED.as_str(),
            HookDenialKind::InputSerialization,
        );
    };
    run_hook_script(&hook.script, &text, hook.timeout_seconds)
}

/// 승인 거부·직렬화 실패 거부. 이벤트 문구와 함께 세부 사유를 담음.
/// 종류는 호출부(관측)가 문구가 아니라 `kind`로 판정.
fn blocked(event: &str, reason: &str, kind: HookDenialKind) -> HookRun {
    HookRun::Denied {
        reason: format!("{} ({reason})", gate_reject_text(event)),
        kind,
    }
}

/// 이벤트 이름을 `'static` 표 상수로 되돌림. 목록 밖 이벤트는 없음으로 버림.
fn static_event(event: &str) -> Option<&'static str> {
    match event {
        HOOK_EVENT_PRE_TOOL_USE => Some(HOOK_EVENT_PRE_TOOL_USE),
        HOOK_EVENT_POST_TOOL_USE => Some(HOOK_EVENT_POST_TOOL_USE),
        HOOK_EVENT_SESSION_START => Some(HOOK_EVENT_SESSION_START),
        HOOK_EVENT_USER_PROMPT_SUBMIT => Some(HOOK_EVENT_USER_PROMPT_SUBMIT),
        HOOK_EVENT_STOP => Some(HOOK_EVENT_STOP),
        HOOK_EVENT_SESSION_END => Some(HOOK_EVENT_SESSION_END),
        _ => None,
    }
}
