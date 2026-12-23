//! 대기 목록 세션 범위 창구(`first_pending_of`·`last_decided_of`) 시험. 세션별 고르기 동작만 맡음.
//! 회신 라우트 전체는 `session_approval_route` 시험이, 목록 전체 조회는 `approval_board`가 맡음.

use std::time::Duration;

use snap_core::server::approval::ApprovalBoard;
use snap_core::tools::Approval;

const DEADLINE: Duration = Duration::from_secs(60);

#[allow(clippy::expect_used)] // 시험 재료 준비. 실패하면 그 자체가 결함이다.
fn register(board: &ApprovalBoard, session_id: &str, description: &str) -> String {
    board
        .try_register(session_id, description, DEADLINE)
        .expect("register succeeds")
}

/// 등록 순서 그대로 그 세션의 첫 대기 건을 고름. 결정한 건은 다음 확인에서 빠짐.
#[test]
fn picks_first_waiting_of_its_own_session() {
    let board = ApprovalBoard::new();
    let first = register(&board, "sess-1", "첫 번째");
    let second = register(&board, "sess-1", "두 번째");

    assert_eq!(
        board.first_pending_of("sess-1").as_deref(),
        Some(first.as_str()),
        "먼저 등록된 건이 먼저 고여야 함"
    );

    board
        .decide(&first, Approval::Approved)
        .expect("decide succeeds");

    assert_eq!(
        board.first_pending_of("sess-1").as_deref(),
        Some(second.as_str()),
        "첫 건을 결정한 뒤에는 다음 건이 고여야 함"
    );
}

/// 다른 세션의 건은 고르지 않음. 그 세션에 대기 건이 없으면 없음.
#[test]
fn never_picks_another_session_request() {
    let board = ApprovalBoard::new();
    register(&board, "sess-1", "다른 세션의 건");

    assert_eq!(
        board.first_pending_of("sess-2"),
        None,
        "대기 건이 없는 세션은 없음을 돌려줌"
    );
    assert_eq!(
        board.pending().len(),
        1,
        "다른 세션의 건은 목록에는 그대로 남아야 함"
    );
}

/// 이미 결정한 건과 만료된 건은 고르지 않음.
#[test]
fn skips_decided_and_expired_requests() {
    let board = ApprovalBoard::new();
    let decided = register(&board, "sess-1", "이미 결정한 건");
    board
        .decide(&decided, Approval::Approved)
        .expect("decide succeeds");
    let waiting = register(&board, "sess-1", "만료될 건");
    register(&board, "sess-1", "대기 중 건");
    std::thread::sleep(Duration::from_millis(5));

    assert_eq!(
        board.first_pending_of("sess-1").as_deref(),
        Some(waiting.as_str()),
        "미결정·미만료 건만 고여야 함"
    );
}

/// 그 세션의 마지막 결정 결과와 그 열쇠를 알려줌. 그 세션에 건이 없으면 없음.
#[test]
fn reports_last_decision_of_its_own_session() {
    let board = ApprovalBoard::new();
    let first = register(&board, "sess-1", "첫 번째");
    board
        .decide(&first, Approval::Approved)
        .expect("decide succeeds");
    let last = register(&board, "sess-1", "두 번째");
    board
        .decide(&last, Approval::Rejected)
        .expect("decide succeeds");

    assert_eq!(
        board.last_decided_of("sess-1"),
        Some((last, Approval::Rejected)),
        "가장 나중에 확정된 건을 돌려줌"
    );
    assert_eq!(
        board.last_decided_of("sess-2"),
        None,
        "건이 없는 세션은 없음을 돌려줌"
    );
}
