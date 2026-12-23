//! 확인 요청 알림 채널 확인. 대기 목록 등록이 구독자에게 닿는지, 구독자 없음·한도를 본다.

use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;

use snap_core::server::approval::ApprovalBoard;

/// 목록 창구 확인에 쓰는 세션 ID.
const SESSION_ID: &str = "sess-approval-notice";

/// 대기 확인에 쓰는 넉넉한 기한.
const DEADLINE: Duration = Duration::from_secs(60);

/// 확인 요청이 올라가면 구독자가 열쇠·설명을 받음.
#[test]
fn register_notifies_subscriber() {
    let board = ApprovalBoard::new();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let hook = Arc::new({
        let seen = Arc::clone(&seen);
        move |key: &str, description: &str| {
            seen.lock()
                .expect("lock is held")
                .push((key.to_owned(), description.to_owned()))
        }
    });
    board.notice().add(hook);

    let key = board
        .try_register(SESSION_ID, "명령 실행 확인", DEADLINE)
        .expect("register succeeds");

    let seen = seen.lock().expect("lock is held");
    assert_eq!(
        seen.len(),
        1,
        "one notice for one registered request: {seen:?}"
    );
    assert_eq!(seen[0].0, key, "notice carries the issued key");
    assert_eq!(
        seen[0].1, "명령 실행 확인",
        "notice carries the request description"
    );
}

/// 등록이 실패하면 알림이 나가지 않음.
#[test]
fn failed_register_does_not_notify() {
    let board = ApprovalBoard::new();
    let seen = Arc::new(Mutex::new(0usize));
    let hook = Arc::new({
        let seen = Arc::clone(&seen);
        move |_key: &str, _description: &str| {
            *seen.lock().expect("lock is held") += 1;
        }
    });
    board.notice().add(hook);

    // 대기 한도를 채운 뒤에는 등록이 실패함.
    for index in 0..64 {
        board
            .try_register(SESSION_ID, &format!("요청 {index}"), DEADLINE)
            .expect("fill the board");
    }
    let before = *seen.lock().expect("lock is held");
    let result = board.try_register(SESSION_ID, "한도 초과 요청", DEADLINE);
    let after = *seen.lock().expect("lock is held");

    assert!(result.is_err(), "board limit rejects the extra request");
    assert_eq!(before, after, "failed register sends no notice");
}

/// 구독자가 없어도 등록은 그대로 됨(실행 동작 불변).
#[test]
fn register_works_without_subscriber() {
    let board = ApprovalBoard::new();

    let result = board.try_register(SESSION_ID, "확인 요청", DEADLINE);

    assert!(result.is_ok(), "register works with an empty channel");
    assert_eq!(
        board.pending().len(),
        1,
        "the request is still on the board"
    );
}
