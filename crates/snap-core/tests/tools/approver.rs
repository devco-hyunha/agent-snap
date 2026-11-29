//! T1 시험: 승인자 책임. 가짜 승인자로 승인·거부·만료 왕복 확인.

use snap_core::tools::Approval;
use snap_core::tools::Approver;

use crate::materials::StaticApprover;

#[test]
fn approver_returns_approved() {
    let approver = StaticApprover::new(Approval::Approved);

    let approval = approver.approve("run_command", "명령 실행 확인");

    assert_eq!(approval, Approval::Approved, "approved round trip");
    assert!(approval.is_allowed(), "approved allows execution");
}

#[test]
fn approver_returns_rejected() {
    let approver = StaticApprover::new(Approval::Rejected);

    let approval = approver.approve("run_command", "명령 실행 확인");

    assert_eq!(approval, Approval::Rejected, "rejected round trip");
    assert!(!approval.is_allowed(), "rejected blocks execution");
}

#[test]
fn approver_returns_expired() {
    let approver = StaticApprover::new(Approval::Expired);

    let approval = approver.approve("run_command", "명령 실행 확인");

    assert_eq!(approval, Approval::Expired, "expired round trip");
    assert!(!approval.is_allowed(), "expired blocks execution");
}
