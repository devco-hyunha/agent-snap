//! 라우터 핸들러 공통 보조. 인증 헤더 추출과 JSON 응답 변환.

use axum::http::HeaderMap;
use axum::http::header::AUTHORIZATION;
use axum::response::Response;
use serde::Serialize;

use crate::server::listener::reply::status_response;

/// 헤더에서 Authorization 문자열 추출. 형식이 맞지 않으면 없음 반환.
pub(super) fn header_of(headers: &HeaderMap) -> Option<&str> {
    headers.get(AUTHORIZATION)?.to_str().ok()
}

/// 상태 코드와 선택적 직렬화 본문을 JSON HTTP 응답으로 변환.
pub(super) fn json_response<T: Serialize>(status: u16, body: Option<T>) -> Response {
    let value = body
        .map(|item| serde_json::to_value(item).unwrap_or_default())
        .unwrap_or_default();
    status_response(status, value)
}
