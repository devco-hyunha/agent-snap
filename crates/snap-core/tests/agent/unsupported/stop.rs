//! 미지원 감지 정지 책임 시험. 표 코드 정지와 표 밖 코드 실패 유지만 확인.

use snap_core::agent::FallbackPoint;
use snap_core::agent::LoopOutcome;

use crate::r#loop::materials::config;
use crate::r#loop::materials::loop_request;
use crate::r#loop::run::run_with_scripts;
use crate::registry::registry;
use crate::script::MockScript;
use crate::server::MockServer;

/// 감지 표 코드 하나. 400은 재시도 후보가 아니라 루프가 한 번만 열음.
const UNSUPPORTED_CODE: u16 = 400;

#[tokio::test]
async fn loop_stops_with_unsupported_error_on_table_code() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    let registry = registry();
    let config = config();

    let outcome = run_with_scripts(
        &server,
        &registry,
        &config,
        &loop_request(),
        &[MockScript::with_status(UNSUPPORTED_CODE)],
    )
    .await;

    assert!(
        matches!(
            outcome,
            LoopOutcome::Unsupported {
                error: _,
                record: _,
                switches: _
            }
        ),
        "table code stops the loop with the unsupported outcome: {outcome:?}"
    );
    let LoopOutcome::Unsupported {
        error,
        record,
        switches: _,
    } = outcome
    else {
        return;
    };
    assert_eq!(
        error.code, UNSUPPORTED_CODE,
        "stop reason carries the server code"
    );
    assert_eq!(
        error.fallback,
        FallbackPoint::ToolUnsupported {
            code: UNSUPPORTED_CODE
        },
        "stop reason carries the fallback point"
    );
    assert_eq!(
        record.messages().len(),
        2,
        "record keeps system and user messages at the stop point"
    );
    assert_eq!(
        server.requests().snapshot().len(),
        1,
        "loop sends one request before stopping"
    );

    server.stop();
}

#[tokio::test]
async fn loop_keeps_failed_outcome_for_code_outside_table() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    let registry = registry();
    let config = config();

    let outcome = run_with_scripts(
        &server,
        &registry,
        &config,
        &loop_request(),
        &[MockScript::with_status(403)],
    )
    .await;

    assert!(
        matches!(outcome, LoopOutcome::Failed { .. }),
        "code outside the table stays a transport failure: {outcome:?}"
    );

    server.stop();
}
