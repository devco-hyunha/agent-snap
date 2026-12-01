//! 응답 후 연결 닫힘 규칙 확인. 조각 후 닫힘·조각 없이 닫힘.
use std::time::Duration;

use crate::fixtures::ChunkRead;
use crate::fixtures::RawClient;
use crate::script::MockScript;
use crate::script::StreamStep;
use crate::script::StreamStop;
use crate::server::MockServer;

/// 조각을 읽을 때 쓰는 넉넉한 대기 하한.
const READ_WAIT: Duration = Duration::from_millis(600);

/// 조각 전송 뒤 끊기. 조각 수신과 연결 종료를 확인.
#[tokio::test]
async fn cut_after_chunks_closes_connection() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    server.enqueue(
        MockScript::ok()
            .with_body(vec![StreamStep::chunk("data: first\n\n")])
            .with_stop(StreamStop::Cut),
    );

    check_connection_closes_after_chunk(&server, b"data: first\n\n").await;
    server.stop();
}

/// 본문 없이 연결만 끊기. 조각 없이 연결 종료를 확인.
#[tokio::test]
async fn drop_without_chunks_closes_connection() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    server.enqueue(MockScript::ok().with_stop(StreamStop::Drop));

    check_connection_closes_without_chunk(&server).await;
    server.stop();
}

/// End 규칙. 끝 표시 뒤 연결 종료.
#[tokio::test]
async fn end_after_chunks_closes_connection() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    server.enqueue(
        MockScript::ok()
            .with_body(vec![StreamStep::chunk("data: last\n\n")])
            .with_stop(StreamStop::End),
    );

    check_connection_closes_after_chunk(&server, b"data: last\n\n").await;
    server.stop();
}

/// 기대 조각 수신 뒤 연결 종료를 검사.
async fn check_connection_closes_after_chunk(server: &MockServer, expected: &[u8]) {
    #[allow(clippy::unwrap_used)]
    let mut client = RawClient::connect(server.address()).await.unwrap();
    #[allow(clippy::unwrap_used)]
    let head = client
        .send("POST", "/v1/chat/completions", &[], "")
        .await
        .unwrap();
    assert_eq!(head.status, 200);

    #[allow(clippy::unwrap_used)]
    let chunk = client.read_chunk(READ_WAIT).await.unwrap();
    assert_eq!(chunk, ChunkRead::Chunk(expected.to_vec()));

    #[allow(clippy::unwrap_used)]
    let closed = client.read_chunk(READ_WAIT).await.unwrap();
    assert_eq!(closed, ChunkRead::End);
}

/// 조각 없이 연결 종료만 검사.
async fn check_connection_closes_without_chunk(server: &MockServer) {
    #[allow(clippy::unwrap_used)]
    let mut client = RawClient::connect(server.address()).await.unwrap();
    #[allow(clippy::unwrap_used)]
    let head = client
        .send("POST", "/v1/chat/completions", &[], "")
        .await
        .unwrap();
    assert_eq!(head.status, 200);

    #[allow(clippy::unwrap_used)]
    let closed = client.read_chunk(READ_WAIT).await.unwrap();
    assert_eq!(closed, ChunkRead::End);
}
