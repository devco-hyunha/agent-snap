//! 에이전트 루프 상수 자리. 반복 상한·기본 온도·미지원 4x 코드 표를 담음.

/// 루프 기본 반복 상한. 도구 라운드 단위로 셈.
pub const DEFAULT_MAX_TOOL_ROUNDS: u32 = 8;

/// 도구 호출 요청 기본 온도. 작은 모델의 도구 호출 신뢰성 근거(arXiv 2609.07370).
pub const DEFAULT_AGENT_TEMPERATURE: f64 = 0.0;

/// 도구 미지원 감지 4x 상태 코드 표. 결정 25 5절의 다시 볼 점 목록을 따른다.
pub const TOOL_UNSUPPORTED_STATUS_CODES: [u16; 7] = [400, 404, 405, 406, 415, 422, 501];
