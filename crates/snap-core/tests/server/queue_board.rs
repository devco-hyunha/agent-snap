//! 중간 지시 큐 자리(`QueueBoard`) 단위 시험. 쌓음·한도·가져 감·수정·취소·개수 세션별 분리 확인.

use snap_core::server::session::queue_board::PushError;
use snap_core::server::session::queue_board::QueueBoard;
use snap_core::server::session::queue_board::RemoveError;
use snap_core::server::session::queue_board::UpdateError;

/// 깊이 한도 시험에 쓰는 기본 값.
const DEPTH: usize = 5;

/// 깊이 안에 있는 지시는 순서대로 쌓인다.
#[test]
fn pushes_messages_in_order_within_depth() {
    let board = QueueBoard::new();

    board.push("sess-1", "첫째", DEPTH).expect("first push");
    board.push("sess-1", "둘째", DEPTH).expect("second push");

    assert_eq!(board.depth_of("sess-1"), 2, "두 지시가 쌓임");
    assert_eq!(
        board.drain("sess-1"),
        vec!["첫째", "둘째"],
        "쌓인 순서 그대로"
    );
}

/// 깊이 한도를 넘으면 거부하고 쌓지 않는다.
#[test]
fn refuses_message_beyond_depth() {
    let board = QueueBoard::new();
    for index in 0..DEPTH {
        board
            .push("sess-1", &format!("지시 {index}"), DEPTH)
            .expect("push within depth");
    }

    let outcome = board.push("sess-1", "한도 초과", DEPTH);

    assert_eq!(outcome, Err(PushError::Full), "한도를 넘으면 거부");
    assert_eq!(board.depth_of("sess-1"), DEPTH, "거부된 지시는 쌓이지 않음");
}

/// 가져 가면 큐가 비고 다시 쌓을 수 있다.
#[test]
fn drain_empties_the_queue() {
    let board = QueueBoard::new();
    board.push("sess-1", "지시", DEPTH).expect("push");

    let drained = board.drain("sess-1");

    assert_eq!(drained, vec!["지시"], "가져 온 지시");
    assert_eq!(board.depth_of("sess-1"), 0, "가져 간 뒤 큐는 빔");
    board
        .push("sess-1", "다음 지시", DEPTH)
        .expect("push after drain");
    assert_eq!(board.depth_of("sess-1"), 1, "빈 큐에 다시 쌓임");
}

/// 세션별 큐는 서로 섞이지 않는다.
#[test]
fn queues_are_kept_per_session() {
    let board = QueueBoard::new();
    board.push("sess-1", "첫째", DEPTH).expect("first push");
    board.push("sess-2", "둘째", DEPTH).expect("second push");

    assert_eq!(board.depth_of("sess-1"), 1, "첫째 세션 한 건");
    assert_eq!(board.depth_of("sess-2"), 1, "둘째 세션 한 건");
    assert_eq!(board.drain("sess-1"), vec!["첫째"], "자기 세션 지시만");
    assert_eq!(board.depth_of("sess-2"), 1, "다른 세션은 그대로");
}

/// 없는 세션은 개수 0·빈 목록으로 받는다.
#[test]
fn missing_session_has_empty_queue() {
    let board = QueueBoard::new();

    assert_eq!(board.depth_of("no-such"), 0, "개수는 0");
    assert!(board.drain("no-such").is_empty(), "가져 올 것도 없음");
}

/// 해당 인덱스 지시가 새 메시지로 제자리에서 바뀐다.
#[test]
fn updates_message_in_place() {
    let board = QueueBoard::new();
    board.push("sess-1", "원본", DEPTH).expect("push");

    board.update("sess-1", 0, "수정본").expect("update");

    assert_eq!(board.drain("sess-1"), vec!["수정본"], "제자리에서 수정됨");
}

/// 없는 인덱스 수정은 범위 밖 오류로 끝나고 큐는 그대로다.
#[test]
fn update_beyond_index_is_out_of_range() {
    let board = QueueBoard::new();
    board.push("sess-1", "원본", DEPTH).expect("push");

    assert_eq!(
        board.update("sess-1", 5, "수정본"),
        Err(UpdateError::IndexOutOfRange),
        "없는 인덱스"
    );
    assert_eq!(board.depth_of("sess-1"), 1, "수정 실패 시 큐는 그대로");
}

/// 해당 인덱스 지시가 빠지고 빼낸 지시가 돌려온다.
#[test]
fn removes_message_at_index() {
    let board = QueueBoard::new();
    board.push("sess-1", "첫째", DEPTH).expect("push 1");
    board.push("sess-1", "둘째", DEPTH).expect("push 2");

    let removed = board.remove("sess-1", 1).expect("remove");

    assert_eq!(removed, "둘째", "인덱스 지시가 돌려옴");
    assert_eq!(board.drain("sess-1"), vec!["첫째"], "나머지는 남음");
}

/// 없는 인덱스 취소는 범위 밖 오류로 끝나고 큐는 그대로다.
#[test]
fn remove_beyond_index_is_out_of_range() {
    let board = QueueBoard::new();
    board.push("sess-1", "첫째", DEPTH).expect("push");

    assert_eq!(
        board.remove("sess-1", 3),
        Err(RemoveError::IndexOutOfRange),
        "없는 인덱스"
    );
    assert_eq!(board.depth_of("sess-1"), 1, "취소 실패 시 큐는 그대로");
}
