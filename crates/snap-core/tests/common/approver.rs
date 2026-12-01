//! 승인자 재료. 항상 승인으로 답하는 승인자 골격.
//! 설정·폴더 재료는 `materials`가 담당.

use snap_core::tools::Approval;
use snap_core::tools::Approver;

/// 항상 승인으로 답하는 승인자.
pub struct AllowAll;

impl Approver for AllowAll {
    fn approve(&self, _tool_name: &str, _action: &str) -> Approval {
        Approval::Approved
    }
}

/// 시험용 승인자. 항상 승인으로 답함.
pub fn approver() -> AllowAll {
    AllowAll
}
