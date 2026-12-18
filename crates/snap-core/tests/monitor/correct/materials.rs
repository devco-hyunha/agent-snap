//! 교정 루프 시험 재료. 델타 조각, 모의 서버 전송 조립. 감지 골격은 공용 재료 정본을 씀.

use std::net::SocketAddr;
use std::time::Duration;

use snap_core::llm::ChunkDelta;
use snap_core::llm::EndpointKind;
use snap_core::llm::FieldText;
use snap_core::llm::HttpTransport;
use snap_core::llm::TransportTimings;

/// 본문 델타 조각 하나.
pub(crate) fn content_chunk(text: &str) -> ChunkDelta {
    ChunkDelta {
        content: FieldText::Text(text.to_owned()),
        reasoning: Vec::new(),
        tool_calls: Vec::new(),
        unknown_fields: Default::default(),
        usage: None,
        finish_reason: None,
    }
}

/// 모의 서버 주소로 향하는 `base_url`(`/v1`까지 포함).
pub(crate) fn base_url(address: SocketAddr) -> String {
    format!("http://{address}/v1")
}

/// 시험용 시간 값. 헤더·유휴는 짧게 잡아 끊김을 빨리 확인.
pub(crate) fn timings() -> TransportTimings {
    TransportTimings {
        connect: Duration::from_secs(5),
        header_wait: Duration::from_secs(2),
        stream_idle: Duration::from_millis(120),
    }
}

/// 모의 서버로 향하는 전송 구현.
pub(crate) fn transport(address: SocketAddr) -> HttpTransport {
    HttpTransport::with_timings(&base_url(address), EndpointKind::Openai, None, timings())
}
