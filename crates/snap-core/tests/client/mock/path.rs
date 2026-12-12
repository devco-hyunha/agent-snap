//! 모의 서버가 받은 요청 줄 단정. `kind`별 요청 경로와 메서드 확인.

use snap_core::llm::EndpointKind;

use crate::mock::materials::send_and_record;
use crate::script::MockScript;
use crate::server::MockServer;

#[tokio::test]
async fn mock_server_receives_chat_completions_path() {
    #[allow(clippy::unwrap_used)]
    let server = MockServer::start().await.unwrap();
    server.enqueue(MockScript::ok());

    let recorded = send_and_record(&server, EndpointKind::Openai, None).await;

    assert_eq!(recorded.method, "POST");
    assert_eq!(recorded.path, "/v1/chat/completions");

    server.stop();
}
