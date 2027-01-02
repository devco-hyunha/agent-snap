//! 비동기 승인자 트레이트. 승인 응답을 future로 받음.
//!
//! 동시 대기(승인 응답·승인 기한·취소) 조립은 `approval::gate`가 맡음.

use std::future::Future;
use std::pin::Pin;

use crate::tools::approval::action_type::ApprovalAction;
use crate::tools::approval::result::Approval;

/// 승인 응답 future. 게이트가 `select!`로 함께 듣는 future.
pub type ApprovalFuture<'a> = Pin<Box<dyn Future<Output = Approval> + Send + 'a>>;

/// 대화형 질문 응답 future. 사용자가 답변하면 `Some(답변)`, 거부·만료·취소면 `None`.
pub type QuestionFuture<'a> = Pin<Box<dyn Future<Output = Option<String>> + Send + 'a>>;

/// 비동기 승인자 계약. L1 기본 구현은 `run_command`마다 확인을 부름.
/// 승인자 미주입은 `ToolContext`에 이 트레이트가 없을 때로, 게이트는 `Missing`을 냄. `Send + Sync` 초계는 `execute` 브리지 워커 스레드 사용에 필요함.
pub trait AsyncApprover: Send + Sync {
    /// 동작 단위 확인을 받고 승인 응답 future를 만듦.
    fn request(&self, action: ApprovalAction) -> ApprovalFuture<'_>;

    /// 대화형 질문을 보내고 사용자 회신 문자열을 기다림.
    fn ask_question<'a>(&'a self, question: &'a str) -> QuestionFuture<'a> {
        let action = ApprovalAction {
            description: format!("[question] {question}"),
            action_key: "question".to_owned(),
            tool_name: "ask_user".to_owned(),
            command: question.to_owned(),
            working_dir: String::new(),
        };
        Box::pin(async move {
            let approval = self.request(action).await;
            approval.is_allowed().then(|| question.to_owned())
        })
    }
}
