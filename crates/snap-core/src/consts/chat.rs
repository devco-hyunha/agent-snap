//! 대화형 슬래시 커맨드 상수. 커맨드 이름만 둠.

/// 슬래시 커맨드 접두 문자. 커맨드 원문 첫 글자.
pub const COMMAND_PREFIX: char = '/';

/// 모델 목록 커맨드 이름. 접두 없이 쓰는 이름만 둠.
pub const MODELS_COMMAND: &str = "models";

/// 세션 목록 커맨드 이름.
pub const SESSIONS_COMMAND: &str = "sessions";

/// 세션 전환 커맨드 이름.
pub const SESSION_COMMAND: &str = "session";

/// 2단 압축 커맨드 이름. 접두 없이 쓰는 이름만 둠.
pub const COMPACT_COMMAND: &str = "compact";

/// 명령 목록 커맨드 이름. 접두 없이 쓰는 이름만 둠.
pub const HELP_COMMAND: &str = "help";

/// 계획 모드 토글 커맨드 이름. 접두 없이 쓰는 이름만 둠.
pub const PLAN_COMMAND: &str = "plan";
