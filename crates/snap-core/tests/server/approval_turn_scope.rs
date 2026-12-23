//! 승인 요청 구독자의 턴 범위 확인. 같은 대기 목록을 쓰는 두 턴이 각각 한 건씩만 쌓는지 본다.
//! 감시 관행 계승: 한 턴의 구독자가 다음 턴으로 새지 않는다.

use std::sync::Arc;
use std::time::Duration;

use snap_core::server::approval::ApprovalBoard;
use snap_core::server::audit::AuditRecorder;
use snap_core::server::session::live_wiring::LiveTurnWiring;
use snap_core::server::session::live_wiring::subscribe_approval;
use snap_core::server::stream::live_board::LiveBoard;
use snap_core::server::stream::live_contract::LiveEvent;
use snap_core::session::RecordRedactor;

use crate::workspace::workspace;

/// 확인에 쓰는 세션 식별 값.
const SESSION_ID: &str = "sess-approval-turns";

/// 확인 요청에 쓰는 넉넉한 기한.
const DEADLINE: Duration = Duration::from_secs(60);

/// 이 확인이 보는 것은 스트림 자리이므로 감사 기록 자리는 임시 폴더 하나로 충분함.
fn audit_recorder(working_dir: &std::path::Path) -> Arc<AuditRecorder> {
    Arc::new(AuditRecorder::new(
        working_dir,
        SESSION_ID,
        Arc::new(RecordRedactor::new()),
    ))
}

/// 두 턴이 순서대로 돌고 각각 확인 요청을 올리면, 각 턴 자리에 한 건씩만 쌓인다.
#[test]
fn second_turn_does_not_replay_first_turn_notice() {
    let ws = workspace();
    let board = Arc::new(LiveBoard::new());
    let approval = Arc::new(ApprovalBoard::new());
    let audit = audit_recorder(ws.dir());

    let first = LiveTurnWiring {
        board: &board,
        approval: &approval,
        audit: &audit,
    };
    let subscriber = subscribe_approval(&first, SESSION_ID);
    approval
        .try_register(SESSION_ID, "첫 턴 확인 요청", DEADLINE)
        .expect("first register succeeds");
    subscriber.detach();

    let second = LiveTurnWiring {
        board: &board,
        approval: &approval,
        audit: &audit,
    };
    let second_subscriber = subscribe_approval(&second, SESSION_ID);
    approval
        .try_register(SESSION_ID, "두 번째 턴 확인 요청", DEADLINE)
        .expect("second register succeeds");
    second_subscriber.detach();

    let events = board.snapshot(SESSION_ID);
    let requests = events
        .iter()
        .filter(|event| matches!(event, LiveEvent::ApprovalRequest { .. }))
        .collect::<Vec<&LiveEvent>>();
    assert_eq!(
        requests.len(),
        2,
        "two turns push one request each, not a duplicate from the first turn: {requests:?}"
    );

    let descriptions = requests
        .iter()
        .map(|event| match event {
            LiveEvent::ApprovalRequest { description, .. } => description.as_str(),
            _ => "",
        })
        .collect::<Vec<&str>>();
    assert_eq!(
        descriptions,
        vec!["첫 턴 확인 요청", "두 번째 턴 확인 요청"],
        "each turn keeps only its own request"
    );
}

/// 구독자 값을 버리면 떼지와 같은 결과. 이후 등록이 그 턴 자리에 쌓이지 않음.
#[test]
fn dropped_subscriber_stops_receiving_notices() {
    let ws = workspace();
    let board = Arc::new(LiveBoard::new());
    let approval = Arc::new(ApprovalBoard::new());

    let audit = audit_recorder(ws.dir());
    let wiring = LiveTurnWiring {
        board: &board,
        approval: &approval,
        audit: &audit,
    };
    let subscriber = subscribe_approval(&wiring, SESSION_ID);
    drop(subscriber);

    approval
        .try_register(SESSION_ID, "버린 뒤 확인 요청", DEADLINE)
        .expect("register succeeds");

    assert!(
        board.snapshot(SESSION_ID).is_empty(),
        "dropping the subscriber stops its notices"
    );
    assert_eq!(
        approval.pending().len(),
        1,
        "the request still reaches the shared board"
    );
}

/// 구독자를 떼면 이후 등록이 그 턴 자리에 쌓이지 않음.
#[test]
fn detached_subscriber_stops_receiving_notices() {
    let ws = workspace();
    let board = Arc::new(LiveBoard::new());
    let approval = Arc::new(ApprovalBoard::new());

    let audit = audit_recorder(ws.dir());
    let wiring = LiveTurnWiring {
        board: &board,
        approval: &approval,
        audit: &audit,
    };
    let subscriber = subscribe_approval(&wiring, SESSION_ID);
    subscriber.detach();

    approval
        .try_register(SESSION_ID, "끊긴 뒤 확인 요청", DEADLINE)
        .expect("register succeeds");

    assert!(
        board.snapshot(SESSION_ID).is_empty(),
        "a detached subscriber pushes nothing"
    );
    assert_eq!(
        approval.pending().len(),
        1,
        "the request still reaches the shared board"
    );
}
