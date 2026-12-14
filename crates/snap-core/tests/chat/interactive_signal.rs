//! 인터럽트 감시 배선 시험. 취소 토큰을 넘겨도 감시가 먼저 끝나고,
//! 토큰이 이미 취소됐으면 기다리지 않음을 확인. 유닉스 감시 자체는 OS 시그널을
//! 보내야 하므로 여기서는 배선 계약(소유 토큰·즉시 종료)만 확인.

use tokio_util::sync::CancellationToken;

/// 이미 취소된 토큰: 감시가 기다리지 않고 바로 끝나는지 확인.
#[tokio::test]
async fn an_already_cancelled_token_ends_the_watch_at_once() {
    let cancel = CancellationToken::new();
    cancel.cancel();

    // 이미 취소면 감시가 바로 끝나므로 대기가 필요 없음(타임아웃 없이 통과해야 함).
    snap_core::agent::chat::watch_interrupt(cancel).await;
}

/// 감시 도중 토큰을 취소해도 감시가 끝나는지 확인.
#[tokio::test]
async fn cancelling_the_token_ends_the_watch() {
    let cancel = CancellationToken::new();
    let watch = tokio::spawn(snap_core::agent::chat::watch_interrupt(cancel.clone()));

    cancel.cancel();

    // 토큰 취소가 감시 종료를 보장함: 감시 작업이 안에 끝나야 함.
    let done = tokio::time::timeout(std::time::Duration::from_secs(5), watch).await;
    assert!(
        done.expect("watch ends when the token is cancelled")
            .is_ok(),
        "the watch task finishes without panic"
    );
    assert!(cancel.is_cancelled(), "the token stays cancelled");
}
