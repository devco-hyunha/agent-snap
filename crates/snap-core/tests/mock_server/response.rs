//! 스크립트 규격을 axum 응답으로 바꿈.
use axum::body::Body;
use axum::http::Response;
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::response::IntoResponse;

use crate::body::ChunkBody;
use crate::script::MockScript;

/// 기본 콘텐츠 타입. 스크립트가 같은 헤더를 주지 않으면 이 값을 씀.
const DEFAULT_CONTENT_TYPE: &str = "text/event-stream";

/// 응답 스크립트를 axum 응답으로 바꿈. 헤더 지연은 핸들러가 먼저 처리함.
///
/// 콘텐츠 타입은 스크립트가 정하면 그 값을 쓰고, 정하지 않았을 때만 기본값을 씀.
/// 헤더를 추가만 하면 기본값이 남아 두 개로 나가므로 콘텐츠 타입은 걸러 냄.
pub fn build_response(script: &MockScript) -> axum::response::Response {
    let Ok(status) = StatusCode::from_u16(script.status) else {
        return Response::new(Body::empty()).into_response();
    };
    let body = Body::new(ChunkBody::new(script.body.clone(), script.stop));
    let custom = script
        .headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(CONTENT_TYPE.as_str()));
    let mut builder = Response::builder().status(status);
    match custom {
        // 빈 값은 콘텐츠 타입을 보내지 않겠다는 뜻.
        Some((_, value)) if !value.is_empty() => {
            builder = builder.header(CONTENT_TYPE, value);
        }
        None => {
            builder = builder.header(CONTENT_TYPE, DEFAULT_CONTENT_TYPE);
        }
        Some(_) => {}
    }
    for (name, value) in script
        .headers
        .iter()
        .filter(|(name, _)| !name.eq_ignore_ascii_case(CONTENT_TYPE.as_str()))
    {
        builder = builder.header(name, value);
    }
    builder
        .body(body)
        .map(IntoResponse::into_response)
        .unwrap_or_else(|_| Response::new(Body::empty()).into_response())
}
