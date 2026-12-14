//! 대화형 루프 시그널 감시. 턴 실행 중 감지되면 취소 토큰을 취소하고 끝남.
//! 취소 실행 자체는 취소 토큰 정본이 맡고 여기서는 감지 후 부르기만 함.
//! 플랫폼 차이는 OS별 파일 관례를 따름: 유닉스 파일 하나, 그 밖은 없음.

use tokio_util::sync::CancellationToken;

/// 콘솔 인터럽트 감시. 감지하면 토큰을 취소하고 끝남.
/// 토큰이 이미 취소되면 기다리지 않고 끝냄.
#[cfg(unix)]
pub async fn watch_interrupt(cancel: CancellationToken) {
    use tokio::signal::unix::{SignalKind, signal};
    let Ok(mut received) = signal(SignalKind::interrupt()) else {
        return;
    };
    tokio::select! {
        _ = received.recv() => cancel.cancel(),
        _ = cancel.cancelled() => {}
    }
}

/// 그 밖의 플랫폼에서는 콘솔 인터럽트 감시 창구가 없음. 토큰이 취소될 때까지 기다림.
#[cfg(not(unix))]
pub async fn watch_interrupt(cancel: CancellationToken) {
    cancel.cancelled().await;
}
