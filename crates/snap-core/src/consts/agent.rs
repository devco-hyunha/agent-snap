//! 에이전트 루프 상수. 반복 상한·기본 온도·미지원 4x 코드 표·글자 형식 상한.

/// 루프 기본 반복 상한. 도구 라운드 단위.
pub const DEFAULT_MAX_TOOL_ROUNDS: u32 = 8;

/// 글자 형식 지시문에 담는 등록 도구 상한. OpenAI 공식 안내 기준.
pub const TEXT_PROTOCOL_TOOL_GUIDE_LIMIT: usize = 20;

/// 도구 호출 요청 기본 온도.
pub const DEFAULT_AGENT_TEMPERATURE: f64 = 0.0;

/// 도구 미지원 감지 4x 상태 코드 표.
pub const TOOL_UNSUPPORTED_STATUS_CODES: [u16; 7] = [400, 404, 405, 406, 415, 422, 501];
