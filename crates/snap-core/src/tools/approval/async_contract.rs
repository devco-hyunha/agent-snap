//! 비동기 승인자 트레이트. 승인 응답을 future로 받음.
//!
//! 동시 대기(승인 응답·승인 기한·취소) 조립은 `approval::gate`가 맡음.

use std::future::Future;
use std::pin::Pin;

use crate::tools::approval::action_type::ApprovalAction;
use crate::tools::approval::result::Approval;

/// 승인 응답 future. 게이트가 `select!`로 함께 듣는 future.
pub type ApprovalFuture<'a> = Pin<Box<dyn Future<Output = Approval> + Send + 'a>>;

/// 비동기 승인자 계약. L1 기본 구현은 `run_command`마다 확인을 부름.
///
/// 승인자 미주입은 `ToolContext`에 이 트레이트가 없을 때이고, 게이트는 기다리지 않고 `Missing`을 냄.
///
/// `Send + Sync` 초계: `execute` 브리지의 워커 스레드가 컨텍스트째로 승인자를 쓰기 위해 필요함(결정 49).
pub trait AsyncApprover: Send + Sync {
    /// 동작 단위 확인을 받고 승인 응답 future를 만듦.
    fn request(&self, action: ApprovalAction) -> ApprovalFuture<'_>;
}
