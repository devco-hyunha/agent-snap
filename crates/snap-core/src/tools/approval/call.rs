//! 도구 호출 승인 판별. `Tool`을 승인 게이트 창구 계약(`ApprovalCall`)으로 묶음.
//! 판정 본문(쓰기 판정·표식 소비·게이트 대기)은 `gate::approval_call`이 맡고, 여기서는 연결만 맡음.

use serde_json::Value;

use crate::tools::ApprovalAction;
use crate::tools::ApprovalOutcome;
use crate::tools::Tool;
use crate::tools::ToolContext;
use crate::tools::approval::action::approval_action;
use crate::tools::approval::gate::ApprovalCall;
use crate::tools::approval::gate::approval_call;

/// 도구 실행 승인 창구. 도구 승인은 도구 표식을 쓰고, 동작 단위는 인자에서 조립.
struct ToolApprovalCall<'a>(&'a dyn Tool, &'a ToolContext<'a>);

impl ApprovalCall for ToolApprovalCall<'_> {
    fn executes_writes(&self) -> bool {
        self.0.executes_writes()
    }

    fn consumes_tool_mark(&self) -> bool {
        true
    }

    fn approval_action(&self, arguments: &Value) -> ApprovalAction {
        approval_action(self.0, arguments, self.1)
    }
}

/// 도구 호출 하나를 승인 판정. 판정 본문은 `gate::approval_call`이 맡음.
pub(crate) async fn approval_of(
    tool: &dyn Tool,
    arguments: &Value,
    context: &ToolContext<'_>,
) -> ApprovalOutcome {
    approval_call(&ToolApprovalCall(tool, context), arguments, context).await
}
