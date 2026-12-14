//! 라우트 응답 변환. 정본 함수의 결과(상태 코드·본문·서식 이벤트)를 HTTP 응답으로 바꿈.
//! 거부 응답도 상태 코드는 정본 표가 정하고 본문은 결과 요약을 담음.

use axum::http::HeaderValue;
use axum::http::StatusCode;
use axum::http::header::CACHE_CONTROL;
use axum::http::header::CONTENT_TYPE;
use axum::response::IntoResponse;
use axum::response::Response;
use serde_json::Value;

use crate::consts::server::RETRY_HEADER;
use crate::consts::server::SSE_CONTENT_TYPE;
use crate::consts::server::STREAM_RETRY_MS;
use crate::server::stream::types::FormattedEvent;

/// 상태 코드와 json 본문을 담은 응답을 만듦. 상태 코드가 잘못되면 500으로 맞춤.
pub fn status_response(status: u16, body: Value) -> Response {
    let status = status_of(status);
    let text = serde_json::to_string(&body).unwrap_or_default();
    (status, text).into_response()
}

/// 서식 이벤트 목록을 SSE 응답으로 보냄. 재연결 대기 시간 헤더를 함께 실음.
pub fn sse_response(status: u16, events: &[FormattedEvent]) -> Response {
    let status = status_of(status);
    let text = events.iter().map(render_event).collect::<String>();
    let mut response = (status, text).into_response();
    let headers = response.headers_mut();
    headers.insert(CONTENT_TYPE, header_value(SSE_CONTENT_TYPE));
    headers.insert(CACHE_CONTROL, header_value("no-cache"));
    headers.insert(RETRY_HEADER, header_value(&STREAM_RETRY_MS.to_string()));
    response
}

/// 서식 이벤트 하나를 SSE 표준 서식 문자열로 바꿈.
#[must_use]
pub fn render_event(event: &FormattedEvent) -> String {
    format!(
        "event: {}\nid: {}\ndata: {}\n\n",
        event.event, event.id, event.data
    )
}

/// 상태 코드를 검증해 잘못되면 500으로 바꿈.
fn status_of(status: u16) -> StatusCode {
    StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
}

/// 헤더 값을 만듦. 형식이 맞지 않으면 빈 값(헤더 생략 효과 아님, 빈 문자열).
fn header_value(text: &str) -> HeaderValue {
    HeaderValue::from_str(text).unwrap_or_else(|_| HeaderValue::from_static(""))
}
