//! 재시도 래퍼 포함 시험. 조립 결과에 래퍼가 있음.

use snap_core::llm::LlmClient;
use snap_core::llm::StreamReceiver;
use tokio_util::sync::CancellationToken;

use crate::build::materials::bundle_for;
use crate::request::materials::request_with_user_message;
use crate::script::MockScript;
use crate::script::StreamStep;
use crate::script::StreamStop;
use crate::server::MockServer;
use crate::stream::payload::FIRST_CHUNK;

/// 429 뒤 재시도 래퍼가 한 번 더 열기를 수행.
#[tokio::test]
#[allow(clippy::unwrap_used, clippy::expect_used)]
async fn assembled_client_reopens_after_rate_limit() {
    let server = MockServer::start().await.unwrap();
    server.enqueue(MockScript::with_status(429));
    server.enqueue(MockScript::ok().with_body(vec![
        StreamStep::chunk(FIRST_CHUNK),
        StreamStep::Stop(StreamStop::End),
    ]));

    let bundle = bundle_for(&server, "sk-buildvalue123");
    let mut receiver = bundle
        .client
        .open(&request_with_user_message(), CancellationToken::new())
        .await
        .expect("wrapped client reopens after rate limit");
    let outcome = receiver.finish().expect("reopened stream finishes");

    assert_eq!(outcome.delta.content, "가", "reopened stream restores body");
    assert_eq!(
        server.requests().snapshot().len(),
        2,
        "retry wrapper opens the request twice"
    );

    server.stop();
}
