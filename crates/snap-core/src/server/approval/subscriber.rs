//! 확인 요청 알림 구독자의 턴 단위 자리. 등록은 한 번이고 알림은 등록 뒤에만 나간다.
//! 구독자 목록 자체는 정본(`ApprovalRequestNotice`)이 들고, 여기서는 붙였다 뗀다는 표시만 맡음.

use std::sync::Arc;
use std::sync::Mutex;

use crate::server::approval::ApprovalRequestHook;
use crate::server::approval::ApprovalRequestNotice;

/// 확인 요청 알림 구독자 하나와 붙였다 뗀다. 값이 버려지면 알림이 멈추고, `detach()`를 불러도 같은 결과.
#[derive(Debug)]
pub struct ApprovalSubscriber {
    /// 알림을 멈추면 참. 붙인 뒤부터 알림을 받고, 떼면 안 받음.
    live: Arc<Mutex<bool>>,
}

impl ApprovalSubscriber {
    /// 구독자를 알림 채널에 단 뒤 자기 자신을 돌려줌. 붙인 뒤부터 알림을 받음.
    #[must_use]
    pub fn attach(notice: &ApprovalRequestNotice, hook: ApprovalRequestHook) -> Self {
        let live = Arc::new(Mutex::new(true));
        let flag = Arc::clone(&live);
        notice.add(Arc::new(move |key: &str, description: &str| {
            let sending = flag.lock().is_ok_and(|on| *on);
            if sending {
                hook(key, description);
            }
        }));
        Self { live }
    }

    /// 알림을 멈춤. 이미 보낸 알림은 그대로 두고 이후 등록만 알림을 안 받음.
    pub fn detach(&self) {
        if let Ok(mut live) = self.live.lock() {
            *live = false;
        }
    }
}

impl Drop for ApprovalSubscriber {
    /// 값이 버려지면 알림을 멈춤. `detach()`를 부른 것과 같은 결과.
    fn drop(&mut self) {
        self.detach();
    }
}
