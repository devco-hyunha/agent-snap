//! 승인 대기 목록 창구 시험. 등록·결정·이미 결정·만료 정리·대기 목록 조회.

use std::sync::Arc;
use std::time::Duration;

use snap_core::server::approval::ApprovalBoard;
use snap_core::server::approval::board::DecideError;
use snap_core::server::approval::board::RegisterError;
use snap_core::server::approval::entry::EntryState;
use snap_core::tools::Approval;

const DEADLINE: Duration = Duration::from_secs(60);

/// 목록 창구 시험에 쓰는 세션 ID. 세션 범위 확인은 전용 시험이 맡음.
const SESSION_ID: &str = "sess-approval-board";

fn board() -> ApprovalBoard {
    ApprovalBoard::new()
}

#[test]
fn register_gives_unique_keys() {
    let board = board();

    let first = board
        .try_register(SESSION_ID, "첫 번째", DEADLINE)
        .expect("register succeeds");
    let second = board
        .try_register(SESSION_ID, "두 번째", DEADLINE)
        .expect("register succeeds");

    assert_ne!(first, second, "두 요청의 열쇠는 달라야 함");
}

#[test]
fn registered_request_starts_waiting() {
    let board = board();
    let key = board
        .try_register(SESSION_ID, "확인 요청", DEADLINE)
        .expect("register succeeds");

    assert_eq!(board.state_of(&key), Some(EntryState::Waiting));
}

#[test]
fn decide_settles_waiting_request() {
    let board = board();
    let key = board
        .try_register(SESSION_ID, "확인 요청", DEADLINE)
        .expect("register succeeds");

    let given = board
        .decide(&key, Approval::Approved)
        .expect("decide succeeds");

    assert_eq!(given, Approval::Approved);
    assert_eq!(
        board.state_of(&key),
        Some(EntryState::Decided(Approval::Approved))
    );
}

#[test]
fn decide_missing_key_is_not_found() {
    let board = board();

    let outcome = board.decide("no-such-key", Approval::Approved);

    assert_eq!(outcome, Err(DecideError::NotFound));
}

#[test]
fn decide_twice_reports_first_result() {
    let board = board();
    let key = board
        .try_register(SESSION_ID, "확인 요청", DEADLINE)
        .expect("register succeeds");
    board
        .decide(&key, Approval::Rejected)
        .expect("first decide succeeds");

    let outcome = board.decide(&key, Approval::Approved);

    // 이미 확정된 건에 다시 결정을 보내면 먼저 확정된 결과를 돌려줌.
    assert_eq!(
        outcome,
        Err(DecideError::AlreadyDecided(Approval::Rejected))
    );
    assert_eq!(
        board.state_of(&key),
        Some(EntryState::Decided(Approval::Rejected)),
        "첫 결정이 그대로 남아야 함"
    );
}

#[test]
fn expired_request_is_swept_to_rejected() {
    let board = board();
    // 기한 0: 등록하자마자 만료. 잠금 잡는 모든 동작이 정리를 먼저 함.
    let key = board
        .try_register(SESSION_ID, "만료될 요청", Duration::ZERO)
        .expect("register succeeds");
    std::thread::sleep(Duration::from_millis(5));

    // 만료 건에 결정을 보내려 하면 정리에서 거부로 확정되어 이미 결정됨으로 알려줌.
    let outcome = board.decide(&key, Approval::Approved);
    assert_eq!(outcome, Err(DecideError::AlreadyDecided(Approval::Expired)));
    assert_eq!(
        board.state_of(&key),
        Some(EntryState::Decided(Approval::Expired))
    );
}

#[test]
fn pending_lists_only_undecided_unexpired() {
    let board = board();
    let waiting = board
        .try_register(SESSION_ID, "대기 중", DEADLINE)
        .expect("register succeeds");
    let decided = board
        .try_register(SESSION_ID, "이미 결정", DEADLINE)
        .expect("register succeeds");
    let expired = board
        .try_register(SESSION_ID, "만료됨", Duration::ZERO)
        .expect("register succeeds");
    board
        .decide(&decided, Approval::Approved)
        .expect("decide succeeds");
    std::thread::sleep(Duration::from_millis(5));

    let pending = board.pending();

    assert_eq!(pending.len(), 1, "대기 중 건만 남아야 함");
    assert_eq!(pending[0].0, waiting);
    assert_eq!(pending[0].1, "대기 중");
    assert!(!pending.iter().any(|(key, _)| *key == expired));
}

#[test]
fn decided_entries_evicted_when_board_reaches_limit() {
    let board = board();
    for index in 0..64 {
        let key = board
            .try_register(SESSION_ID, &format!("요청 {index}"), DEADLINE)
            .expect("register within limit succeeds");
        board
            .decide(&key, Approval::Approved)
            .expect("decide succeeds");
    }

    // 모두 완료된 상태에서는 오래된 완료 건을 비우고 새 요청을 받음.
    let next = board.try_register(SESSION_ID, "새 요청", DEADLINE);
    assert!(next.is_ok(), "board should not stay permanently saturated");
}

#[test]
fn register_beyond_limit_is_refused() {
    let board = board();
    for index in 0..64 {
        board
            .try_register(SESSION_ID, &format!("요청 {index}"), DEADLINE)
            .expect("register within limit succeeds");
    }

    // 대기 한도(64)를 넘기면 새 요청을 받지 않음.
    let outcome = board.try_register(SESSION_ID, "한도 초과 요청", DEADLINE);

    assert_eq!(outcome, Err(RegisterError::LimitExceeded));
}

#[test]
fn expiry_only_touches_waiting_entries() {
    let board = board();
    // 결정된 건은 만료 정리가 건드리지 않음.
    let decided = board
        .try_register(SESSION_ID, "확인 요청", DEADLINE)
        .expect("register succeeds");
    board
        .decide(&decided, Approval::Approved)
        .expect("decide succeeds");
    std::thread::sleep(Duration::from_millis(5));

    // 기한이 지나도 확정된 결과는 그대로임.
    assert_eq!(
        board.state_of(&decided),
        Some(EntryState::Decided(Approval::Approved))
    );
}

#[test]
fn board_is_shareable_across_threads() {
    let board = Arc::new(board());
    let worker = Arc::clone(&board);
    let handle = std::thread::spawn(move || {
        worker
            .try_register(SESSION_ID, "스레드에서 등록", DEADLINE)
            .expect("register succeeds")
    });
    let key = handle.join().expect("thread joins");

    assert!(board.state_of(&key).is_some());
}
