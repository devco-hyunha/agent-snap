//! 승인 요청 알림 채널. 확인 요청이 대기 목록에 올라갈 때 열쇠·설명을 알리고,
//! 구독자가 없으면 아무것도 하지 않음.
//! 감시 관행 계승: 알림은 승인 대기·실행 경로를 막지 않는다(보내지 못해도 요청은 그대로 등록된다).

use std::sync::Arc;
use std::sync::Mutex;

/// 승인 요청 알림 구독자 하나. 대기 목록에 올라간 요청의 열쇠·설명을 받음.
pub type ApprovalRequestHook = Arc<dyn Fn(&str, &str) + Send + Sync>;

/// 승인 요청 알림 채널. 구독자는 호출부가 달고, 요청마다 한 번.
#[derive(Default)]
pub struct ApprovalRequestNotice {
    /// 알림 구독자 목록. 빈 목록이면 알림을 보내지 않음.
    hooks: Mutex<Vec<ApprovalRequestHook>>,
}

impl ApprovalRequestNotice {
    /// 빈 알림 채널.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 알림 구독자를 하나 더함. 잠금 실패는 무시함.
    pub fn add(&self, hook: ApprovalRequestHook) {
        let Ok(mut hooks) = self.hooks.lock() else {
            return;
        };
        hooks.push(hook);
    }

    /// 확인 요청이 올라갔음을 구독자들에게 알림. 잠금 실패는 무시하고 계속 감.
    pub fn notify(&self, key: &str, description: &str) {
        let Ok(hooks) = self.hooks.lock() else {
            return;
        };
        for hook in hooks.iter() {
            hook(key, description);
        }
    }
}
