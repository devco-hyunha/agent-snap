//! 에이전트 루프 상수. 반복 상한·기본 온도·미지원 4x 코드 표·글자 형식 상한·AGENTS.md 이름과 상한·실행과 승인 기한.

/// 루프 기본 반복 상한. 도구 라운드 단위.
pub const DEFAULT_MAX_TOOL_ROUNDS: u32 = 8;

/// 루트가 읽는 AGENTS.md 파일 이름.
pub const PROJECT_RULES_FILE_NAME: &str = "AGENTS.md";

/// AGENTS.md 원문 상한 바이트. Codex 기본값(32 KiB)을 채택. 넘기면 잘라 넣지 않고 길이만 표시.
pub const PROJECT_RULES_MAX_BYTES: usize = 32 * 1024;

/// 글자 형식 지시문에 담는 등록 도구 상한. OpenAI 공식 안내 기준.
pub const TEXT_PROTOCOL_TOOL_GUIDE_LIMIT: usize = 20;

/// 도구 호출 요청 기본 온도.
pub const DEFAULT_AGENT_TEMPERATURE: f64 = 0.0;

/// 도구 미지원 감지 4x 상태 코드 표.
pub const TOOL_UNSUPPORTED_STATUS_CODES: [u16; 7] = [400, 404, 405, 406, 415, 422, 501];

/// `run_command` 실행 기한 기본값 초. 넘기면 백그라운드 전환 표시로 넘김.
pub const DEFAULT_RUN_COMMAND_SECONDS: u64 = 600;

/// 승인 응답 기한 기본값 초. 기한 내 응답 없으면 거부로 기록.
pub const DEFAULT_APPROVAL_SECONDS: u64 = 300;

/// `execute` 스크립트 실행 시간 상한 기본값 초.
pub const DEFAULT_SCRIPT_TIMEOUT_SECONDS: u64 = 30;

/// 백그라운드 주기 점검 간격 기본값 초.
pub const DEFAULT_WAKE_INTERVAL_SECONDS: u64 = 30;

/// 중간 지시 큐 깊이 기본값. 이 수를 넘기면 새 지시를 거부함.
pub const DEFAULT_QUEUE_DEPTH: usize = 5;
