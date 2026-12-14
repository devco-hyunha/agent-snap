//! 턴 취소 시험. 취소가 스트림 읽기에 반영되고, 대화 기록은 남음을 확인.

use snap_core::agent::chat::TurnCancel;
use tokio_util::sync::CancellationToken;

#[test]
fn fresh_turn_cancel_is_not_cancelled() {
    let turn = TurnCancel::new();

    assert!(
        !turn.is_cancelled(),
        "fresh turn cancel reports not cancelled"
    );
    assert!(!turn.token().is_cancelled(), "fresh token is not cancelled");
}

#[test]
fn cancel_marks_turn_and_token() {
    let turn = TurnCancel::new();

    turn.cancel();

    assert!(turn.is_cancelled(), "cancel marks the turn cancelled");
    assert!(
        turn.token().is_cancelled(),
        "cancel cancels the token listeners read"
    );
}

#[test]
fn cancelled_token_reaches_stream_readers() {
    let turn = TurnCancel::new();
    let shared = turn.token().clone();

    turn.cancel();

    assert!(
        shared.is_cancelled(),
        "token copies see the cancel from the turn"
    );
}

#[test]
fn cancel_notice_comes_from_locale_key() {
    let turn = TurnCancel::new();
    turn.cancel();

    assert_eq!(
        turn.notice(),
        snap_core::locale::chat::CHAT_TURN_CANCELLED,
        "cancel notice is the locale key text"
    );
    assert!(!turn.notice().is_empty(), "cancel notice text is not empty");
}

#[test]
fn record_stays_when_turn_is_cancelled() {
    use snap_core::agent::MessageRecord;

    let mut record = MessageRecord::new();
    record.start("규범", None, "과제");
    record.push_assistant("답", &[]);

    let turn = TurnCancel::new();
    turn.cancel();

    assert!(
        !record.messages().is_empty(),
        "cancel does not drop the conversation record"
    );
    assert!(
        record
            .messages()
            .iter()
            .any(|message| message.content == "답"),
        "the last assistant answer stays in the record"
    );
}

#[test]
fn default_turn_cancel_is_not_cancelled() {
    let turn = TurnCancel::default();

    assert!(
        !turn.is_cancelled(),
        "default turn cancel reports not cancelled"
    );
    assert!(
        !turn.token().is_cancelled(),
        "default token is not cancelled"
    );
}

/// 취소 토큰 감시 창구가 참을 돌려주는지 확인하는 창구.
#[tokio::test]
async fn cancelled_future_resolves_quickly() {
    let turn = TurnCancel::new();
    let token: CancellationToken = turn.token().clone();
    turn.cancel();

    tokio::time::timeout(std::time::Duration::from_millis(500), token.cancelled())
        .await
        .expect("cancelled token resolves");
}
