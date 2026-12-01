//! 요청 본문 읽기 재료. 모의 서버가 기록한 요청 본문에서 메시지 본문을 꺼냄.

use crate::server::MockServer;

/// 왕복 응답에서 받은 요청 본문 JSON.
#[allow(clippy::expect_used)]
pub(crate) fn body_of(server: &MockServer, index: usize) -> serde_json::Value {
    let recorded = server
        .requests()
        .snapshot()
        .get(index)
        .map(|request| request.body_text())
        .expect("mock server records the request");
    serde_json::from_str(&recorded).expect("recorded body is json")
}

/// 요청 본문에서 시스템 메시지 본문만 찾음.
pub(crate) fn system_content_of(body: &serde_json::Value) -> String {
    let messages = body.get("messages").and_then(serde_json::Value::as_array);
    let Some(messages) = messages else {
        return String::new();
    };
    messages
        .iter()
        .filter_map(serde_json::Value::as_object)
        .find(|message| message.get("role").and_then(serde_json::Value::as_str) == Some("system"))
        .and_then(|message| message.get("content").and_then(serde_json::Value::as_str))
        .map(str::to_owned)
        .unwrap_or_default()
}

/// 왕복 응답의 요청 본문에서 도구 결과 메시지 본문만 돌려줌.
pub(crate) fn tool_content_of(server: &MockServer, index: usize) -> Option<String> {
    let body = body_of(server, index);
    let messages = body.get("messages").and_then(serde_json::Value::as_array);
    let tool_message = messages.and_then(|messages| {
        messages
            .iter()
            .filter_map(serde_json::Value::as_object)
            .find(|message| message.get("role").and_then(serde_json::Value::as_str) == Some("tool"))
    })?;
    tool_message
        .get("content")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned)
}
