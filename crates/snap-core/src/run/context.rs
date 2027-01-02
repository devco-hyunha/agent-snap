//! 단발 실행 도구 컨텍스트 조립. 작업 폴더·설정 폴더·설정으로 컨텍스트를 만듦.
//! 단발 실행은 확인을 받을 창구가 없으므로 승인자는 거부로 고정함.

use std::path::Path;

use crate::config::types::Config;
use crate::tools::Approval;
use crate::tools::ApprovalAction;
use crate::tools::ApprovalFuture;
use crate::tools::Approver;
use crate::tools::AsyncApprover;
use crate::tools::RuleRow;
use crate::tools::RuleVerdict;
use crate::tools::ToolContext;
use crate::tools::background::BackgroundList;
use crate::tools::judge;
use crate::tools::matches_rule;
use tokio_util::sync::CancellationToken;

/// 거부로 답하는 비동기 승인자. 단발 실행은 확인을 받을 창구가 없으므로 항상 거부.
pub struct RejectAll;

impl Approver for RejectAll {
    fn approve(&self, _tool_name: &str, _action: &str) -> Approval {
        Approval::Rejected
    }
}

impl AsyncApprover for RejectAll {
    fn request(&self, _action: ApprovalAction) -> ApprovalFuture<'_> {
        Box::pin(async { Approval::Rejected })
    }
}

/// 규칙 테이블을 쓰는 비동기 승인자. `RuleApprover`와 같은 로직을 `AsyncApprover`로 구현.
pub struct AsyncRuleApprover<'a> {
    rules: &'a [RuleRow],
    inner: &'a dyn AsyncApprover,
}

impl<'a> AsyncRuleApprover<'a> {
    /// 규칙 테이블과 내부 승인자로 비동기 승인자를 만듦.
    pub const fn new(rules: &'a [RuleRow], inner: &'a dyn AsyncApprover) -> Self {
        Self { rules, inner }
    }
}

impl AsyncApprover for AsyncRuleApprover<'_> {
    fn request(&self, action: ApprovalAction) -> ApprovalFuture<'_> {
        // 규칙 매칭 축: `action` 열은 동작 단위 영문 고정 키, `resource` 열은 도구 이름과 명령·경로 원문 모두 비교.
        let by_tool = judge(
            self.rules,
            matches_rule,
            &action.action_key,
            &action.tool_name,
        );
        let by_cmd = if action.command.is_empty() {
            None
        } else {
            Some(judge(
                self.rules,
                matches_rule,
                &action.action_key,
                &action.command,
            ))
        };
        if by_tool.verdict == RuleVerdict::Deny
            || by_cmd
                .as_ref()
                .is_some_and(|o| o.verdict == RuleVerdict::Deny)
        {
            return Box::pin(async { Approval::Rejected });
        }
        if by_tool.verdict == RuleVerdict::Allow
            || by_cmd
                .as_ref()
                .is_some_and(|o| o.verdict == RuleVerdict::Allow)
        {
            return Box::pin(async { Approval::Approved });
        }
        self.inner.request(action)
    }

    fn ask_question<'b>(&'b self, question: &'b str) -> crate::tools::QuestionFuture<'b> {
        self.inner.ask_question(question)
    }
}

/// 항상 승인으로 답하는 비동기 승인자. `--auto-approve` 플래그 경로에서 씀.
pub struct AsyncApproveAll;

impl AsyncApprover for AsyncApproveAll {
    fn request(&self, _action: ApprovalAction) -> ApprovalFuture<'_> {
        Box::pin(async { Approval::Approved })
    }
}

/// 작업 폴더·설정 폴더·설정으로 도구 컨텍스트를 만듦.
/// 규칙 테이블과 승인자·백그라운드 목록은 호출부가 수명을 지키며 넘김.
#[must_use]
pub fn build_context<'a>(
    working_dir: &'a Path,
    config_dir: &'a Path,
    config: &'a Config,
    async_approver: &'a dyn AsyncApprover,
    background: &'a BackgroundList,
) -> ToolContext<'a> {
    ToolContext::with_async_approver(
        working_dir,
        config_dir,
        config,
        &RejectAll, // 동기 승인자는 거부로 고정
        async_approver,
        CancellationToken::new(),
        background,
    )
}
