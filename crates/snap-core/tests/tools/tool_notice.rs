//! 도구 왕복 알림 채널 확인. 시점별 구독자 알림과 구독자 없음 견딤을 본다.

use std::sync::Arc;
use std::sync::Mutex;

use snap_core::tools::ToolMoment;
use snap_core::tools::ToolNotice;

/// 시점별 구독자가 각자 자기 시점의 알림만 받는다.
#[test]
fn notice_reaches_only_its_own_moment() {
    let notice = ToolNotice::new();
    let before_seen = Arc::new(Mutex::new(Vec::new()));
    let after_seen = Arc::new(Mutex::new(Vec::new()));

    let before = Arc::new({
        let seen = Arc::clone(&before_seen);
        move |name: &str| seen.lock().expect("lock is held").push(name.to_owned())
    });
    let after = Arc::new({
        let seen = Arc::clone(&after_seen);
        move |name: &str| seen.lock().expect("lock is held").push(name.to_owned())
    });

    notice.add(ToolMoment::Before, before);
    notice.add(ToolMoment::After, after);

    notice.notify(ToolMoment::Before, "list_dir");
    notice.notify(ToolMoment::After, "list_dir");

    assert_eq!(
        *before_seen.lock().expect("lock is held"),
        vec!["list_dir".to_owned()],
        "before subscriber gets one notice"
    );
    assert_eq!(
        *after_seen.lock().expect("lock is held"),
        vec!["list_dir".to_owned()],
        "after subscriber gets one notice"
    );
}

/// 구독자가 없으면 아무 일도 나지 않는다(기존 실행 동작 불변).
#[test]
fn notice_without_subscribers_does_nothing() {
    let notice = ToolNotice::new();
    notice.notify(ToolMoment::Before, "list_dir");
    notice.notify(ToolMoment::After, "list_dir");
}

/// 같은 시점의 알림은 호출 순서대로 나간다.
#[test]
fn notice_keeps_call_order() {
    let notice = ToolNotice::new();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let hook = Arc::new({
        let seen = Arc::clone(&seen);
        move |name: &str| seen.lock().expect("lock is held").push(name.to_owned())
    });
    notice.add(ToolMoment::After, hook);

    notice.notify(ToolMoment::After, "read_file");
    notice.notify(ToolMoment::After, "list_dir");

    assert_eq!(
        *seen.lock().expect("lock is held"),
        vec!["read_file".to_owned(), "list_dir".to_owned()],
        "notices arrive in call order"
    );
}

/// 쓰기 직전과 끝난 직후가 순서대로 쌓인다.
#[test]
fn notice_keeps_before_and_after_order() {
    let notice = ToolNotice::new();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let before = Arc::new({
        let seen = Arc::clone(&seen);
        move |name: &str| {
            seen.lock()
                .expect("lock is held")
                .push(format!("before:{name}"))
        }
    });
    let after = Arc::new({
        let seen = Arc::clone(&seen);
        move |name: &str| {
            seen.lock()
                .expect("lock is held")
                .push(format!("after:{name}"))
        }
    });
    notice.add(ToolMoment::Before, before);
    notice.add(ToolMoment::After, after);

    notice.notify(ToolMoment::Before, "list_dir");
    notice.notify(ToolMoment::After, "list_dir");

    assert_eq!(
        *seen.lock().expect("lock is held"),
        vec!["before:list_dir".to_owned(), "after:list_dir".to_owned()],
        "tool write and tool end arrive in order"
    );
}
