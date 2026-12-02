//! 루프 입력 재료. 상수·설정·루프 요청 골격.
//! 응답 조각은 `tests/agent/response_chunks`, 도구 등록은 `tests/agent/registry`,
//! 루프 실행은 `loop/run`, 요청 본문 읽기는 `tests/agent/request_body`가 담당.

use std::path::Path;
use std::time::Duration;

use snap_core::agent::LoopRequest;
use snap_core::agent::ToolCallFormat;
use snap_core::config::Config;
use snap_core::config::config_from_str;
use snap_core::llm::TransportTimings;

use crate::materials::test_dir;

/// 시험용 넉넉한 전송 시간 값.
pub(crate) const TEST_TIMINGS: TransportTimings = TransportTimings {
    connect: Duration::from_millis(500),
    header_wait: Duration::from_secs(5),
    stream_idle: Duration::from_secs(5),
};

/// 시험용 모델 식별 값.
pub(crate) const MODEL_ID: &str = "loop-model";

/// 시험용 과제 원문.
pub(crate) const TASK: &str = "과제 한 개";

/// 시험용 규범 본문.
pub(crate) const NORMS: &str = "규범 한 줄";

/// 시험용 AGENTS.md 원문.
pub(crate) const PROJECT_RULES_TEXT: &str = "프로젝트 지시 한 줄";

/// 시험용 도구 이름.
pub(crate) const TOOL_NAME: &str = "fake_tool";

/// 성공 결과 본문.
pub(crate) const TOOL_CONTENT: &str = "도구 결과 본문";

/// 최종 답 본문.
pub(crate) const FINAL_CONTENT: &str = "최종 답";

/// 시험용 설정. 빈 객체 텍스트를 검증 규칙으로 거쳐 만듦.
#[allow(clippy::expect_used)]
pub(crate) fn config() -> Config {
    config_from_str("{}", Path::new("test-snap.jsonc")).expect("test config parses")
}

/// 기본 루프 입력.
pub(crate) fn loop_request() -> LoopRequest {
    LoopRequest::new(MODEL_ID, TASK, NORMS, test_dir().as_path())
}

/// 글자 형식 선언으로 바꾼 루프 입력.
pub(crate) fn text_request() -> LoopRequest {
    let mut request = loop_request();
    request.tool_call_format = ToolCallFormat::Text;
    request
}

/// `auto` 선언 루프 입력.
pub(crate) fn auto_request() -> LoopRequest {
    let mut request = loop_request();
    request.tool_call_format = ToolCallFormat::Auto;
    request
}
