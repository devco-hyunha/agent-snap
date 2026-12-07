//! `ask_user` 시험의 컨텍스트 조립 창구. 배치(비대화형)·대화형 판정을 정해 컨텍스트를 묶는다.

use tokio_util::sync::CancellationToken;

use snap_core::config::Config;
use snap_core::tools::Approver;
use snap_core::tools::AsyncApprover;
use snap_core::tools::ToolContext;
use snap_core::tools::ask_user::QuestionList;

use crate::materials::Workspace;

/// 배치 모드 컨텍스트. 비동기 승인자 없이 질문 목록만 정해 주입한다.
pub fn batch_context<'a>(
    workspace: &'a Workspace,
    config: &'a Config,
    approver: &'a dyn Approver,
    questions: &'a QuestionList,
) -> ToolContext<'a> {
    ToolContext::with_questions(
        workspace.dir(),
        workspace.config_dir(),
        config,
        approver,
        CancellationToken::new(),
        workspace.background(),
        questions,
    )
}

/// 대화형 컨텍스트. 비동기 승인자와 질문 목록을 함께 정해 주입한다.
pub fn interactive_context<'a>(
    workspace: &'a Workspace,
    config: &'a Config,
    approver: &'a dyn Approver,
    async_approver: &'a dyn AsyncApprover,
    questions: &'a QuestionList,
) -> ToolContext<'a> {
    ToolContext::with_async_approver_and_questions(
        workspace.dir(),
        workspace.config_dir(),
        config,
        approver,
        async_approver,
        CancellationToken::new(),
        workspace.background(),
        questions,
    )
}
