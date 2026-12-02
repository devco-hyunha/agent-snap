//! 셸 스폰 상수. OS별 셸 이름·인자·자식 대기 간격만 둠.

/// Windows 셸 실행 파일 이름.
pub const WINDOWS_SHELL_COMMAND: &str = "cmd.exe";

/// Windows 셸이 명령 문자열을 받는 인자.
pub const WINDOWS_SHELL_ARG: &str = "/C";

/// 유닉스 셸 실행 파일 이름.
pub const UNIX_SHELL_COMMAND: &str = "sh";

/// 유닉스 셸이 명령 문자열을 받는 인자.
pub const UNIX_SHELL_ARG: &str = "-c";

/// 자식 대기 간격 밀리초. 기한 감시가 자식을 확인하는 주기.
pub const SPAWN_POLL_INTERVAL_MILLIS: u64 = 20;
