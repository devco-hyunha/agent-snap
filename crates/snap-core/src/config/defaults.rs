//! 설정 필드 기본값을 돌려주는 창구.
//! 상수 원본은 `consts::defaults`. 검증 규칙은 검증 코드.

use crate::agent::format::ToolCallFormat;
use crate::consts::agent::DEFAULT_APPROVAL_SECONDS;
use crate::consts::agent::DEFAULT_RUN_COMMAND_SECONDS;
use crate::consts::agent::DEFAULT_SCRIPT_TIMEOUT_SECONDS;
use crate::consts::agent::DEFAULT_WAKE_INTERVAL_SECONDS;
use crate::consts::defaults::DEFAULT_BACKOFF_MAX_SECONDS;
use crate::consts::defaults::DEFAULT_BACKOFF_MIN_SECONDS;
use crate::consts::defaults::DEFAULT_CONNECT_SECONDS;
use crate::consts::defaults::DEFAULT_CONTEXT_WINDOW;
use crate::consts::defaults::DEFAULT_HEADER_WAIT_SECONDS;
use crate::consts::defaults::DEFAULT_HEALTH_POLL_SECONDS;
use crate::consts::defaults::DEFAULT_HEALTH_WAIT_SECONDS;
use crate::consts::defaults::DEFAULT_LANGUAGE;
use crate::consts::defaults::DEFAULT_RETRIES;
use crate::consts::defaults::DEFAULT_RETRY_AFTER_MAX_SECONDS;
use crate::consts::defaults::DEFAULT_STREAM_IDLE_SECONDS;
use crate::consts::defaults::DEFAULT_TOOL_CALL_FORM;
use crate::consts::server::DEFAULT_SERVER_ALLOW_EXTERNAL;
use crate::consts::server::DEFAULT_SERVER_BIND_ADDRESS;
use crate::consts::server::DEFAULT_SERVER_PORT;
use crate::consts::server::DEFAULT_SERVER_ROTATE_TOKEN;
use crate::consts::threshold::DEFAULT_COMPACT_THRESHOLD_PERCENT;
use crate::consts::threshold::DEFAULT_COMPACT_THRESHOLD_TOKENS;

/// 언어 기본값.
pub(crate) fn default_language() -> String {
    DEFAULT_LANGUAGE.to_owned()
}

/// 재시도 횟수 기본값.
pub(crate) const fn default_retries() -> u64 {
    DEFAULT_RETRIES
}

/// 재시도 대기 최소 기본값.
pub(crate) const fn default_backoff_min() -> f64 {
    DEFAULT_BACKOFF_MIN_SECONDS
}

/// 재시도 대기 최대 기본값.
pub(crate) const fn default_backoff_max() -> f64 {
    DEFAULT_BACKOFF_MAX_SECONDS
}

/// 재시도 권유 최대 기본값.
pub(crate) const fn default_retry_after_max() -> f64 {
    DEFAULT_RETRY_AFTER_MAX_SECONDS
}

/// 연결 시도 기본값.
pub(crate) const fn default_connect_seconds() -> f64 {
    DEFAULT_CONNECT_SECONDS
}

/// 헤더 대기 기본값.
pub(crate) const fn default_header_wait_seconds() -> f64 {
    DEFAULT_HEADER_WAIT_SECONDS
}

/// 스트림 대기 기본값.
pub(crate) const fn default_stream_idle_seconds() -> f64 {
    DEFAULT_STREAM_IDLE_SECONDS
}

/// 헬스 대기 기본값.
pub(crate) const fn default_health_wait_seconds() -> f64 {
    DEFAULT_HEALTH_WAIT_SECONDS
}

/// 헬스 폴링 간격 기본값.
pub(crate) const fn default_health_poll_seconds() -> f64 {
    DEFAULT_HEALTH_POLL_SECONDS
}

/// 맥락 토큰 한도 기본값.
pub(crate) const fn default_context_window() -> u64 {
    DEFAULT_CONTEXT_WINDOW
}

/// 도구 호출 형식 기본값.
pub(crate) const fn default_tool_call_form() -> ToolCallFormat {
    DEFAULT_TOOL_CALL_FORM
}

/// `run_command` 실행 기한 기본값.
pub(crate) const fn default_run_command_seconds() -> u64 {
    DEFAULT_RUN_COMMAND_SECONDS
}

/// 승인 응답 기한 기본값.
pub(crate) const fn default_approval_seconds() -> u64 {
    DEFAULT_APPROVAL_SECONDS
}

/// `execute` 스크립트 시간 상한 기본값.
pub(crate) const fn default_script_timeout_seconds() -> u64 {
    DEFAULT_SCRIPT_TIMEOUT_SECONDS
}

/// 백그라운드 주기 점검 간격 기본값.
pub(crate) const fn default_wake_interval_seconds() -> u64 {
    DEFAULT_WAKE_INTERVAL_SECONDS
}

/// 서버 수신 기본 주소. 로컬 루프백.
pub(crate) fn default_server_bind_address() -> String {
    DEFAULT_SERVER_BIND_ADDRESS.to_owned()
}

/// 서버 기본 포트.
pub(crate) const fn default_server_port() -> u16 {
    DEFAULT_SERVER_PORT
}

/// 서버 기본 외부 바인딩 여부. 꺼짐.
pub(crate) const fn default_server_allow_external() -> bool {
    DEFAULT_SERVER_ALLOW_EXTERNAL
}

/// 서버 기본 토큰 회전 여부. 꺼짐(결정 75).
pub(crate) const fn default_server_rotate_token() -> bool {
    DEFAULT_SERVER_ROTATE_TOKEN
}

/// 압축 임계 퍼센트 기본값(결정 79).
pub(crate) const fn default_compact_threshold_percent() -> u64 {
    DEFAULT_COMPACT_THRESHOLD_PERCENT
}

/// 압축 임계 토큰 수치 기본값(결정 79).
pub(crate) const fn default_compact_threshold_tokens() -> u64 {
    DEFAULT_COMPACT_THRESHOLD_TOKENS
}
