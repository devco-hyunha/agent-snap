//! 서버 승인자 계약 시험. 확인 요청 대기·결정 반영·거부 반영·만료=거부.

use std::sync::Arc;
use std::time::Duration;

use snap_core::server::approval::ApprovalBoard;
use snap_core::server::approval::ServerApprover;
use snap_core::server::session::InterruptBoard;
use snap_core::tools::Approval;
use snap_core::tools::ApprovalAction;
use snap_core::tools::AsyncApprover;

fn action(description: &str) -> ApprovalAction {
    ApprovalAction {
        description: description.to_owned(),
        action_key: "command".to_owned(),
        tool_name: "run_command".to_owned(),
        command: "git status".to_owned(),
        working_dir: ".".to_owned(),
    }
}

/// 대기 목록 한도를 채우는 데 쓰는 넉넉한 기한.
const DEADLINE: Duration = Duration::from_secs(60);

fn approver(deadline: Duration) -> (Arc<ApprovalBoard>, ServerApprover) {
    let board = Arc::new(ApprovalBoard::new());
    let interrupts = Arc::new(InterruptBoard::new());
    let approver = ServerApprover::new(
        Arc::clone(&board),
        deadline,
        Arc::clone(&interrupts),
        SESSION_ID.to_owned(),
    );
    (board, approver)
}

/// 시험용 세션 ID.
const SESSION_ID: &str = "sess-approval-test";

#[tokio::test]
async fn request_registers_pending_entry() {
    let (board, approver) = approver(Duration::from_secs(60));

    let handle = tokio::spawn(async move { approver.request(action("확인 요청")).await });

    // 등록이 대기 목록에 보이는 동안 future는 아직 끝나지 않음.
    let pending = wait_pending(&board).await;
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].1, "확인 요청");
    assert!(!handle.is_finished(), "결정이 오기 전에는 기다림");
}

#[tokio::test]
async fn decision_allows_request() {
    let (board, approver) = approver(Duration::from_secs(60));

    let handle = tokio::spawn(async move { approver.request(action("확인 요청")).await });
    let (key, _) = wait_pending(&board)
        .await
        .into_iter()
        .next()
        .expect("one pending");
    board
        .decide(&key, Approval::Approved)
        .expect("decide succeeds");

    assert_eq!(handle.await.expect("join succeeds"), Approval::Approved);
}

#[tokio::test]
async fn decision_rejects_request() {
    let (board, approver) = approver(Duration::from_secs(60));

    let handle = tokio::spawn(async move { approver.request(action("확인 요청")).await });
    let (key, _) = wait_pending(&board)
        .await
        .into_iter()
        .next()
        .expect("one pending");
    board
        .decide(&key, Approval::Rejected)
        .expect("decide succeeds");

    assert_eq!(handle.await.expect("join succeeds"), Approval::Rejected);
}

#[tokio::test]
async fn expiry_returns_rejected_without_new_state() {
    // 기한이 지나면 거부로 끝남. 새 만료 상태를 쓰지 않음.
    let (_board, approver) = approver(Duration::ZERO);

    let approval = tokio::time::timeout(
        Duration::from_secs(5),
        approver.request(action("만료 요청")),
    )
    .await
    .expect("completes before timeout");

    assert_eq!(approval, Approval::Rejected);
}

#[tokio::test]
async fn decision_winning_before_expiry_returns_it() {
    // 만료 직전에 결정이 오면 결정 결과를 그대로 받음.
    let (board, approver) = approver(Duration::from_millis(500));

    let handle = tokio::spawn(async move { approver.request(action("확인 요청")).await });
    let (key, _) = wait_pending(&board)
        .await
        .into_iter()
        .next()
        .expect("one pending");
    tokio::time::sleep(Duration::from_millis(50)).await;
    board
        .decide(&key, Approval::Approved)
        .expect("decide succeeds");

    assert_eq!(handle.await.expect("join succeeds"), Approval::Approved);
}

#[tokio::test]
async fn full_board_returns_missing() {
    // 대기 한도를 채우면 승인자를 못 물림. 기다리지 않고 거부로 받음(미주입과 같은 방향).
    let board = Arc::new(ApprovalBoard::new());
    for index in 0..64 {
        board
            .try_register(SESSION_ID, &format!("요청 {index}"), DEADLINE)
            .expect("fill the board");
    }
    let interrupts = Arc::new(InterruptBoard::new());
    let approver = ServerApprover::new(
        Arc::clone(&board),
        DEADLINE,
        Arc::clone(&interrupts),
        SESSION_ID.to_owned(),
    );

    let approval = approver.request(action("한도 초과 요청")).await;

    assert_eq!(approval, Approval::Missing);
}

/// interrupt 표시가 서면 대기 중인 요청은 취소로 끝남(결정을 안 받음).
#[tokio::test]
async fn interrupt_halt_cancels_pending_request() {
    let board = Arc::new(ApprovalBoard::new());
    let interrupts = Arc::new(InterruptBoard::new());
    let approver = ServerApprover::new(
        Arc::clone(&board),
        Duration::from_secs(60),
        Arc::clone(&interrupts),
        SESSION_ID.to_owned(),
    );

    let handle = tokio::spawn(async move { approver.request(action("확인 요청")).await });
    wait_pending(&board).await;
    interrupts.hold(SESSION_ID);

    assert_eq!(handle.await.expect("join succeeds"), Approval::Cancelled);
}

/// 등록이 대기 목록에 나타날 때까지 조금씩 확인함.
async fn wait_pending(board: &ApprovalBoard) -> Vec<(String, String)> {
    for _ in 0..50 {
        let pending = board.pending();
        if !pending.is_empty() {
            return pending;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("no pending request appeared");
}
