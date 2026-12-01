//! 목록 HTTP 오류 시험 재료. 상태 오류·enqueue·가리기 검사 보조.
//! 같은 폴더의 재시도 규칙 시험(`retry`)이 상태 오류를 만들어 가리기 검사 보조에 넘김.

use snap_core::llm::ModelsError;
use snap_core::llm::TransportError;

use crate::materials::KEY;
use crate::materials::json_script;
use crate::materials::models_of;
use crate::server::MockServer;

/// 모의 서버에서 조회를 한 번만 해 상태 오류를 받아냄.
#[allow(clippy::expect_used)]
pub(super) async fn status_of(server: &MockServer) -> ModelsError {
    models_of(server)
        .await
        .expect_err("server status ends the list")
}

/// 상태 코드를 지정한 개수만큼 enqueue함.
/// 재시도 규칙은 최대 재시도 `retries`에 시도 `retries + 2`번까지 열음.
pub(super) fn enqueue_status(server: &MockServer, status: u16, attempts: usize) {
    for _ in 0..attempts {
        server.enqueue(json_script(status, "server down"));
    }
}

/// 상태 오류의 Display·Debug에 키·호스트가 없고 가린 요약만 담김.
pub(super) fn assert_status(error: &ModelsError, status: u16) {
    let ModelsError::Transport(TransportError::Status {
        status: code,
        summary,
        retry_after,
    }) = error
    else {
        panic!("test expects status error: {error}");
    };
    assert_eq!(*code, status, "status carries the code");
    assert!(retry_after.is_none(), "no header stays none");

    let display = error.to_string();
    let debug = format!("{error:?}");
    for secret in [KEY, "127.0.0.1"] {
        assert!(
            !display.contains(secret) && !debug.contains(secret),
            "status error hides host and key: {display}"
        );
    }
    assert!(
        !summary.expose().contains(KEY),
        "summary carries no key value"
    );
}
