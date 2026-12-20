//! 상한 초과 알림 시험. 초과 표시가 서 있으면 알림이 한 번만 나감(두 번째부터는 거짓).

#[path = "../src/chat_monitor/mod.rs"]
#[allow(dead_code)] // 시험에선 초과 알림만 쓰고 나머지는 쓰지 않음
mod chat_monitor;
#[path = "../src/wiring_pass.rs"]
#[allow(dead_code)] // 배선 훅이 참조하는 감싼기 선택 모듈이라 함께 읽어 둠
mod wiring_pass;

use std::sync::Arc;
use std::sync::Mutex;

use snap_core::monitor::LimitExceededFlag;

use chat_monitor::notice::LimitNotice;

/// 상한 초과 표시가 서 있으면 초과 알림이 한 번만 나감(두 번째부터는 거짓).
#[test]
fn limit_notice_shows_once_and_then_stays_silent() {
    let limit = Arc::new(LimitExceededFlag::new());
    let notice = LimitNotice {
        limit: Arc::clone(&limit),
        shown: Arc::new(Mutex::new(false)),
    };

    assert!(!notice.check(), "초과 표시 전에는 알림이 나가지 않음");
    limit.raise();
    assert!(notice.check(), "초과 표시가 서 있으면 한 번 알림이 나감");
    assert!(
        !notice.check() && !notice.check(),
        "그 뒤에는 알림이 다시 나가지 않음"
    );
    assert!(
        *notice
            .shown
            .lock()
            .unwrap_or_else(|error| error.into_inner()),
        "보여 주었음 표시가 남음"
    );
}