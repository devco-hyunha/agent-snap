//! 훅 입력 JSON 조립. 이벤트·도구·인자·재시도 사슬 플래그·승인 사유를 한곳에서 묶음.

use serde_json::Value;
use serde_json::json;

use crate::consts::hooks::HOOK_INPUT_APPROVAL_REASON;
use crate::consts::hooks::HOOK_INPUT_EVENT;
use crate::consts::hooks::HOOK_INPUT_INPUTS;
use crate::consts::hooks::HOOK_INPUT_RETRY_CHAIN_ACTIVE;
use crate::consts::hooks::HOOK_INPUT_TOOL;

/// 훅 입력 JSON 하나를 만듦. 재시도 사슬 플래그와 승인 판정 사유(승인·거부 모두)를 함께 실음.
#[must_use]
pub fn hook_input(
    event: &str,
    tool: &str,
    inputs: &Value,
    retry_chain_active: bool,
    approval_reason: Option<&str>,
) -> Value {
    json!({
        HOOK_INPUT_EVENT: event,
        HOOK_INPUT_TOOL: tool,
        HOOK_INPUT_INPUTS: inputs,
        HOOK_INPUT_RETRY_CHAIN_ACTIVE: retry_chain_active,
        HOOK_INPUT_APPROVAL_REASON: approval_reason,
    })
}
