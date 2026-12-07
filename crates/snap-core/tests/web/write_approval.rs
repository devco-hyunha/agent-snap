//! 웹 쓰기 도구 승인 규칙 시험. 승인 통과 시 업로드, 거부 시 미전송을 확인.
//!
//! 도구는 동기 실행이라 모의 서버는 별도 스레드 런타임에서 띄운다.
//! 승인 판별은 루프의 승인 계약(`run_call`)이 맡으므로 시험도 `run_call` 경로를 쓴다.

use snap_core::agent::run_call;
use snap_core::locale::agent::TOOL_APPROVAL_REJECTED;
use snap_core::locale::web::WEB_UPLOAD_DONE;

use crate::context::server_with_sync;
use crate::materials::Workspace;
use crate::materials::config;
use crate::materials::write_call;
use crate::materials::write_context_with_approver;
use crate::materials::write_registry;
use crate::write_approver::AllowAllAsync;
use crate::write_approver::RejectAllAsync;

/// 승인자가 승인하면 업로드가 나간다.
#[tokio::test]
async fn approved_write_uploads_body() {
    let server = server_with_sync(b"ok".to_vec(), Some("text/plain".into()));
    let workspace = Workspace::new();
    let file = workspace.file("note.txt", "hello upload");
    let config = config();
    let approver = AllowAllAsync;
    let context = write_context_with_approver(&workspace, &config, &approver);
    let registry = write_registry();

    let text = run_call(&write_call(&file, &server.base_url()), &registry, &context).await;

    assert!(
        text.contains(WEB_UPLOAD_DONE),
        "approved upload reports success: {text}"
    );
    let requests = server.server.requests().snapshot();
    assert_eq!(requests.len(), 1, "upload sends one request");
    assert_eq!(requests[0].method, "POST", "upload uses POST");
    assert_eq!(requests[0].body, b"hello upload", "upload sends file body");
    server.stop();
}

/// 승인자가 거부하면 업로드가 나가지 않는다.
#[tokio::test]
async fn rejected_write_does_not_upload() {
    let server = server_with_sync(b"ok".to_vec(), Some("text/plain".into()));
    let workspace = Workspace::new();
    let file = workspace.file("blocked.txt", "secret body");
    let config = config();
    let approver = RejectAllAsync;
    let context = write_context_with_approver(&workspace, &config, &approver);
    let registry = write_registry();

    let text = run_call(&write_call(&file, &server.base_url()), &registry, &context).await;

    assert!(
        text.contains(TOOL_APPROVAL_REJECTED),
        "rejected upload reports rejection: {text}"
    );
    assert!(
        server.server.requests().is_empty(),
        "rejected upload must not reach the server"
    );
    server.stop();
}
