//! 승인자 재료. 정한 승인 결과만 돌려주는 승인자 골격.

use snap_core::tools::Approval;
use snap_core::tools::Approver;

/// 가짜 승인자. 정한 승인 결과만 돌려줌.
pub struct StaticApprover {
    /// 시험이 정한 승인 결과.
    pub approval: Approval,
}

impl StaticApprover {
    /// 정한 승인 결과로 확인하는 승인자.
    pub const fn new(approval: Approval) -> Self {
        Self { approval }
    }
}

impl Approver for StaticApprover {
    fn approve(&self, _tool_name: &str, _action: &str) -> Approval {
        self.approval
    }
}

/// 시험용 승인자. 승인으로 고정.
pub const fn approver() -> StaticApprover {
    StaticApprover::new(Approval::Approved)
}
