//! L1(기본) 승인자. 규칙 테이블로 거부를 먼저 가르고, 확인이 필요한 동작만 안는 승인자에게 넘김.
//! L2·L3 판정은 여기 없다(결정 23, 06 배치 항목). 단계 값은 `consts::plan_mode::AutomationStep` 상수만 씀.

use crate::tools::approval::contract::Approver;
use crate::tools::approval::evaluate::judge;
use crate::tools::approval::match_rules::matches_rule;
use crate::tools::approval::result::Approval;
use crate::tools::approval::rule_type::RuleRow;
use crate::tools::approval::rule_type::RuleVerdict;

/// 규칙 테이블을 얹은 L1 승인자.
/// 판정: `deny`는 안 물어보고 거부, `ask`는 안는 승인자에게 확인 요청, `allow`는 승인 처리.
/// 규칙에 어디에도 안 걸리면 확인(`ask`)으로 둔다(기본 동작은 확인).
pub struct RuleApprover<'a> {
    /// 규칙 테이블. 저장 시점의 행 목록을 그대로 받음.
    rules: &'a [RuleRow],

    /// 확인 요청을 넘길 안는 승인자.
    inner: &'a dyn Approver,
}

impl<'a> RuleApprover<'a> {
    /// 규칙 테이블과 안는 승인자로 L1 승인자를 만듦.
    pub const fn new(rules: &'a [RuleRow], inner: &'a dyn Approver) -> Self {
        Self { rules, inner }
    }
}

impl Approver for RuleApprover<'_> {
    /// 규칙 판정 후 확인이 필요할 때만 안는 승인자에 넘김.
    fn approve(&self, tool_name: &str, action: &str) -> Approval {
        let outcome = judge(self.rules, matches_rule, action, tool_name);
        match outcome.verdict {
            RuleVerdict::Deny => Approval::Rejected,
            RuleVerdict::Allow => Approval::Approved,
            RuleVerdict::Ask => self.inner.approve(tool_name, action),
        }
    }
}
