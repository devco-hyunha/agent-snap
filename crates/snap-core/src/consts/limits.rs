//! 한도·상한. 검증이 쓰는 값만 둠.

use crate::consts::read::READ_MAX_BYTES;

/// 허용 `http` 키. 이 목록 밖은 모르는 키로 거부.
pub const ALLOWED_HTTP_KEYS: [&str; 9] = [
    "retries",
    "backoff_min",
    "backoff_max",
    "retry_after_max",
    "connect_seconds",
    "header_wait_seconds",
    "stream_idle_seconds",
    "health_wait_seconds",
    "health_poll_seconds",
];

/// `extra`에 둘 수 없는 예약 키. 요청 본문이 정하는 칸.
pub const RESERVED_EXTRA_KEYS: [&str; 4] = ["model", "messages", "stream", "tools"];

/// 허용 주소 형식 접두. 대소문자는 가리지 않음.
pub const ALLOWED_URL_SCHEMES: [&str; 2] = ["http://", "https://"];

/// 이름 구분자. 선택 키 `엔드포인트이름/모델이름`의 구분자라 이름에 못 씀.
pub const NAME_SEPARATOR: char = '/';

/// 허용 샘플링 항목. 이 목록 밖은 모르는 항목으로 거부.
pub const SAMPLING_ITEMS: [&str; 3] = ["temperature", "top_p", "max_tokens"];

/// 온도 최소.
pub const TEMPERATURE_MIN: f64 = 0.0;

/// 온도 최대.
pub const TEMPERATURE_MAX: f64 = 2.0;

/// 상위 확률 합계 최소(초과). 0은 허용하지 않음.
pub const TOP_P_MIN_EXCLUSIVE: f64 = 0.0;

/// 상위 확률 합계 최대.
pub const TOP_P_MAX: f64 = 1.0;

/// 생성 토큰 수 최소.
pub const MAX_TOKENS_MIN: u64 = 1;

/// 재시도 횟수 최소. 0은 재시도 안 함.
pub const RETRIES_MIN: u64 = 0;

/// 시간 값 하한. 0 초과.
pub const SECONDS_MIN_EXCLUSIVE: f64 = 0.0;

/// 모델 맥락 토큰 한도 최소. 1 이상 정수만 허용.
pub const CONTEXT_WINDOW_MIN: u64 = 1;

/// 에이전트 기한 값 최소. 0은 허용하지 않음.
pub const AGENT_SECONDS_MIN: u64 = 1;

/// 서버 포트 최소. 0은 거부.
pub const SERVER_PORT_MIN: u64 = 1;

/// 서버 포트 최대. 65535를 넘으면 거부.
pub const SERVER_PORT_MAX: u64 = 65535;

/// 허용 `server` 키. 이 목록 밖은 모르는 키로 거부.
pub const ALLOWED_SERVER_KEYS: [&str; 5] = [
    "bind_address",
    "port",
    "allow_external",
    "rotate_token",
    "tls_dir",
];

/// 웹 읽기 기본 결과 바이트 상한. 파일 읽기 한 번의 바이트 상한과 같은 값.
pub const WEB_MAX_BYTES: usize = READ_MAX_BYTES;

/// 허용 `search` 키. 이 목록 밖은 모르는 키로 거부.
pub const ALLOWED_SEARCH_KEYS: [&str; 3] = ["url", "service_url", "key"];

/// 허용 `context` 키. 이 목록 밖은 모르는 키로 거부.
pub const ALLOWED_CONTEXT_KEYS: [&str; 2] = ["compact_percent", "compact_tokens"];

/// 허용 `agent` 키. 이 목록 밖은 모르는 키로 거부.
pub const ALLOWED_AGENT_KEYS: [&str; 10] = [
    "run_command_deadline",
    "approval_deadline",
    "script_timeout_seconds",
    "wake_interval_seconds",
    "queue_depth",
    "enable_web_tools",
    "enable_symbol_tools",
    "enable_execute_tool",
    "prevent_sleep",
    "max_cost",
];

/// `agent` 중 불리언 값만 허용하는 선택 도구 그룹·옵트인 키.
pub const ALLOWED_AGENT_BOOL_KEYS: [&str; 4] = [
    "enable_web_tools",
    "enable_symbol_tools",
    "enable_execute_tool",
    "prevent_sleep",
];

/// 허용 `monitor` 키. 이 목록 밖은 모르는 키로 거부.
pub const ALLOWED_MONITOR_KEYS: [&str; 5] = [
    "enabled",
    "mode",
    "correction_max_attempts",
    "rules",
    "strategy",
];

/// 허용 `monitor.rules` 키. 이 목록 밖은 모르는 키로 거부.
pub const ALLOWED_MONITOR_RULE_KEYS: [&str; 4] = [
    "language_mix",
    "language_drift",
    "repetition",
    "tool_repeat",
];

/// 허용 `monitor.strategy` 키. 이 목록 밖은 모르는 키로 거부.
pub const ALLOWED_MONITOR_STRATEGY_KEYS: [&str; 4] = [
    "language_mix",
    "language_drift",
    "repetition",
    "tool_repeat",
];

/// 허용 교정 전략 이름. 이 목록 밖은 모르는 전략으로 거부.
pub const ALLOWED_STRATEGY_NAMES: [&str; 4] = [
    "continuation",
    "regenerate",
    "sampling",
    "repetition_critique",
];
