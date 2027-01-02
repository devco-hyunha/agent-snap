//! 훅 실행 전 승인 게이트 결합. 도구 실행과 같은 승인 게이트 창구를 씀.
//! 훅 판정은 도구 승인 표식(`approval_mark`)을 타지 않고 훅 표식(`hook_approval_mark`)을 따로 씀.

use crate::consts::hooks::HOOK_EVENT_PRE_TOOL_USE;
use crate::locale::hooks::APPROVAL_ACTION_HOOK_SCRIPT;
use crate::locale::hooks::APPROVAL_REASON_HOOK_MARK;
use crate::locale::hooks::HOOK_POST_REJECTED;
use crate::locale::hooks::HOOK_PRE_REJECTED;
use crate::tools::ApprovalAction;
use crate::tools::ApprovalOutcome;
use crate::tools::ToolContext;
use crate::tools::approval::ApprovalCall;
use crate::tools::approval::approval_call;
use crate::tools::hooks::verdict::HookGateVerdict;
use crate::tools::reason_of;

/// 훅 승인 판정 한 번. 통과·거부와 함께 판정 사유 한 줄을 담음.
/// 승인자 미주입은 기다리지 않고 `Missing`(거부).
pub(crate) async fn hook_approved(context: &ToolContext<'_>) -> HookGateVerdict {
    // 콘솔 승인이 훅 실행을 한 번 승인한 표식이 있으면 표식을 소비하고 승인 처리(호출 단위).
    if context.take_hook_approval_mark() {
        return HookGateVerdict {
            allowed: true,
            reason: APPROVAL_REASON_HOOK_MARK.as_str(),
        };
    }
    let outcome: ApprovalOutcome =
        approval_call(&HookGateCall, &serde_json::Value::Null, context).await;
    HookGateVerdict {
        allowed: outcome.approval.is_allowed(),
        reason: reason_of(outcome.approval),
    }
}

/// 승인 게이트 거부 문구를 이벤트별로 고름. 실행 전 이벤트만 다른 문구를 씀.
#[must_use]
pub(crate) fn gate_reject_text(event: &str) -> &'static str {
    if event == HOOK_EVENT_PRE_TOOL_USE {
        HOOK_PRE_REJECTED.as_str()
    } else {
        HOOK_POST_REJECTED.as_str()
    }
}

/// 훅 승인 판별에 쓰는 호출 계약 하나. 쓰기 판정이 참이라 승인 대상이 됨.
struct HookGateCall;

impl ApprovalCall for HookGateCall {
    fn executes_writes(&self) -> bool {
        true
    }

    fn consumes_tool_mark(&self) -> bool {
        // 훅 판정은 도구 승인 표식을 타지 않음. 훅 표식만 씀(도구 표식과 훅 표식 분리).
        false
    }

    fn approval_action(&self, _arguments: &serde_json::Value) -> ApprovalAction {
        ApprovalAction {
            description: APPROVAL_ACTION_HOOK_SCRIPT.to_owned(),
            action_key: String::new(),
            tool_name: String::new(),
            command: String::new(),
            working_dir: String::new(),
        }
    }
}
