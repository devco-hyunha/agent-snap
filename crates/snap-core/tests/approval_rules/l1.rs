//! L1 승인자 판정 시험. 규칙 테이블을 승인자 계약 위에 얹은 결과를 확인한다.

use std::sync::Mutex;

use snap_core::tools::Approval;
use snap_core::tools::Approver;
use snap_core::tools::RuleApprover;
use snap_core::tools::RuleRow;

/// 안는 승인자에 넘긴 확인 요청을 기록하는 가짜 승인자.
struct RecordingApprover {
    /// 넘긴 확인 요청 수.
    asked: Mutex<usize>,
}

impl RecordingApprover {
    /// 빈 기록으로 시작.
    fn new() -> Self {
        Self {
            asked: Mutex::new(0),
        }
    }

    /// 받은 확인 요청 수.
    fn asked(&self) -> usize {
        #[allow(clippy::expect_used)]
        {
            *self.asked.lock().expect("test lock stays uncontended")
        }
    }
}

/// 확인 요청을 항상 승인으로 답하는 가짜 승인자.
impl Approver for RecordingApprover {
    fn approve(&self, _tool_name: &str, _action: &str) -> Approval {
        #[allow(clippy::expect_used)]
        {
            *self.asked.lock().expect("test lock stays uncontended") += 1;
        }
        Approval::Approved
    }
}

/// 규칙 한 행 묶음.
fn row(action: &str, resource: &str, effect: &str) -> RuleRow {
    RuleRow {
        action: action.to_owned(),
        resource: resource.to_owned(),
        effect: effect.to_owned(),
    }
}

/// `deny` 규칙은 승인자를 거치지 않고 거부로 끝난다.
#[test]
fn deny_rule_rejects_without_asking_inner() {
    let table = vec![row("실행", "git", "deny")];
    let inner = RecordingApprover::new();
    let approver = RuleApprover::new(&table, &inner);

    let approval = approver.approve("git", "실행");

    assert_eq!(approval, Approval::Rejected, "deny rule rejects");
    assert_eq!(inner.asked(), 0, "inner approver is not called");
}

/// `allow` 규칙은 확인 없이 승인으로 끝난다.
#[test]
fn allow_rule_approves_without_asking_inner() {
    let table = vec![row("읽기", "", "allow")];
    let inner = RecordingApprover::new();
    let approver = RuleApprover::new(&table, &inner);

    let approval = approver.approve("git", "읽기");

    assert_eq!(approval, Approval::Approved, "allow rule approves");
    assert_eq!(inner.asked(), 0, "inner approver is not called");
}

/// 규칙에 없으면 안는 승인자에게 확인을 넘긴다(그 답을 그대로 씀).
#[test]
fn unmatched_action_asks_inner_approver() {
    let table = vec![row("실행", "git", "deny")];
    let inner = RecordingApprover::new();
    let approver = RuleApprover::new(&table, &inner);

    let approval = approver.approve("git", "쓰기");

    assert_eq!(approval, Approval::Approved, "inner answer is used");
    assert_eq!(inner.asked(), 1, "inner approver is asked once");
}

/// `ask` 규칙이 걸리면 안는 승인자의 답을 그대로 쓴다.
#[test]
fn ask_rule_asks_inner_approver() {
    let table = vec![row("실행", "docker", "ask")];
    let inner = RecordingApprover::new();
    let approver = RuleApprover::new(&table, &inner);

    let approval = approver.approve("docker", "실행");

    assert_eq!(approval, Approval::Approved, "inner answer is used");
    assert_eq!(inner.asked(), 1, "inner approver is asked once");
}
