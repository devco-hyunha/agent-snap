//! 스크립트 안 도구 호출의 승인 판정 실패 결과 한곳.
//!
//! 판정 본문은 `tools::approval`이 맡고, 이 파일은 스크립트 경로만의 거부 문구만 맡음.

use crate::locale::execute::EXECUTE_APPROVAL_REJECTED;
use crate::tools::ApprovalOutcome;
use crate::tools::ToolOutcome;
use crate::tools::failure;
use crate::tools::reason_of;

/// 승인 판정 실패를 도구 실행 결과 한 줄로 바꿈. 도구 이름과 승인 사유를 함께 밝힘.
pub(crate) fn rejection(outcome: &ApprovalOutcome, name: &str) -> ToolOutcome {
    let reason = reason_of(outcome.approval);
    failure(format!("{EXECUTE_APPROVAL_REJECTED} ({name}): {reason}"))
}
