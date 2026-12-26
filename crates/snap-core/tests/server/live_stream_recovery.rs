//! 실시간 스트림 재연결 복구 확인. `Last-Event-ID` 이후 이벤트만 오는지 본다.
//! 커서 권위는 `after` 번호 하나이고, 끊긴 지점 이전 이벤트는 다시 보내지 않는다.

use snap_core::config::SecretString;
use snap_core::server::stream::LiveBoard;
use snap_core::server::stream::LiveEvent;
use snap_core::server::stream::live_routes::live_stream_route;
use snap_core::server::stream::types::FormattedEvent;
use snap_core::server::stream::types::LiveContext;

use crate::workspace::workspace;

const TOKEN: &str = "live-recovery-token";

/// 임시 작업 폴더와 그 아래 세션 하나를 만든 뒤 복구 확인 재료를 돌려줌.
struct Recovery {
    /// 세션 확인에 쓰는 작업 폴더.
    folder: crate::workspace::Workspace,
}

/// 확인 재료 하나를 만듦. 같은 폴더를 여러 번 이어 붙이는 데 씀.
#[allow(clippy::expect_used)]
fn recovery() -> Recovery {
    let folder = workspace();
    snap_core::session::create_session_file(folder.dir(), "sess-1").expect("session file created");
    Recovery { folder }
}

/// 쌓인 이벤트에서 `after` 번호 목록을 꺼냄.
fn ids_of(events: &[FormattedEvent]) -> Vec<u64> {
    events.iter().map(|event| event.id).collect()
}

/// 재연결 확인 하나. 지정한 커서로 붙으면 어떤 번호가 오는지 돌려줌.
#[must_use]
fn connect(board: &LiveBoard, cursor: Option<&str>, material: &Recovery) -> Vec<u64> {
    let outcome = live_stream_route(
        &LiveContext {
            token: &SecretString::new(TOKEN.to_owned()),
            board,
        },
        Some("Bearer live-recovery-token"),
        cursor,
        "sess-1",
        material.folder.dir(),
    );
    ids_of(&outcome.events)
}

/// 델타 조각 하나.
fn delta(text: &str) -> LiveEvent {
    LiveEvent::AssistantText {
        text: text.to_owned(),
    }
}

/// 헤더가 없으면 쌓인 이벤트를 처음부터 전부 보냄.
#[test]
fn without_header_sends_everything() {
    let board = LiveBoard::new();
    let material = recovery();
    board.push("sess-1", delta("가"));
    board.push("sess-1", delta("나"));
    board.push("sess-1", LiveEvent::SessionEnd);

    assert_eq!(connect(&board, None, &material), vec![1, 2, 3]);
}

/// 끊긴 지점 이후만 옴. 앞 이벤트는 다시 보내지 않음.
#[test]
fn cursor_sends_only_later_events() {
    let board = LiveBoard::new();
    let material = recovery();
    board.push("sess-1", delta("가"));
    board.push("sess-1", delta("나"));
    board.push("sess-1", delta("다"));

    assert_eq!(
        connect(&board, Some("2"), &material),
        vec![3],
        "only events after cursor 2 arrive"
    );
}

/// 커서가 마지막 이벤트면 아무것도 오지 않음.
#[test]
fn cursor_at_end_sends_nothing() {
    let board = LiveBoard::new();
    let material = recovery();
    board.push("sess-1", delta("가"));
    board.push("sess-1", delta("나"));

    assert_eq!(
        connect(&board, Some("2"), &material),
        Vec::<u64>::new(),
        "nothing is left after the last event"
    );
}

/// 커서가 넘치게 커도 빈 응답이고 잘못되지 않음.
#[test]
fn cursor_beyond_end_sends_nothing() {
    let board = LiveBoard::new();
    let material = recovery();
    board.push("sess-1", delta("가"));

    assert_eq!(
        connect(&board, Some("99"), &material),
        Vec::<u64>::new(),
        "a far cursor leaves nothing to send"
    );
}

/// 숫자가 아닌 커서는 첫 번호로 봐서 전부 보냄.
#[test]
fn unparsable_cursor_starts_from_the_beginning() {
    let board = LiveBoard::new();
    let material = recovery();
    board.push("sess-1", delta("가"));
    board.push("sess-1", delta("나"));

    assert_eq!(
        connect(&board, Some("아님"), &material),
        vec![1, 2],
        "a broken cursor falls back to the first number"
    );
}

/// 재접속 뒤 쌓인 이벤트가 이어진 번호로 옴.
#[test]
fn resumed_stream_keeps_numbering() {
    let board = LiveBoard::new();
    let material = recovery();
    board.push("sess-1", delta("가"));
    board.push("sess-1", delta("나"));
    assert_eq!(connect(&board, Some("1"), &material), vec![2]);

    board.push("sess-1", delta("다"));

    assert_eq!(
        connect(&board, Some("2"), &material),
        vec![3],
        "new events keep counting from where the buffer is"
    );
}

/// 한도를 넘긴 뒤 재접속하면 남아 있는 이벤트 전부가 이어진 번호로 옴.
/// 커서가 보관 목록 밖(한도로 밀려 나간 자리)이면 건너뛰지 않고 목록 앞부터 보냄.
#[test]
fn reconnect_after_capacity_sends_all_remaining_events() {
    let board = LiveBoard::new();
    let material = recovery();
    // 한도(256)를 넘는 600개를 쌓으면 앞 344개가 버려지고 커서 300은 목록 밖이 됨.
    for index in 0..600 {
        board.push("sess-1", delta(&index.to_string()));
    }

    assert_eq!(
        connect(&board, Some("300"), &material),
        (345..=600u64).collect::<Vec<u64>>(),
        "every retained event comes back after capacity overflow"
    );
}
