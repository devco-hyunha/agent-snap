//! 셸 스폰 상수. OS별 셸 이름·인자·자식 대기 간격·PowerShell 모듈 경로 기본값만 둠.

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

/// `ProgramFiles` 환경 변수가 없을 때 쓰는 폴백 폴더.
pub const PROGRAM_FILES_FALLBACK: &str = r"C:\Program Files";

/// `SystemRoot` 환경 변수가 없을 때 쓰는 폴백 폴더.
pub const SYSTEM_ROOT_FALLBACK: &str = r"C:\WINDOWS";

/// PowerShell 5.1 사용자 모듈 폴더 상대 경로. 폴백 폴더 뒤 부착 대상.
pub const POWERSHELL_MODULES_FOLDER: &str = r"WindowsPowerShell\Modules";

/// PowerShell 5.1 시스템 모듈 폴더 상대 경로. 폴백 폴더 뒤 부착 대상.
pub const POWERSHELL_SYSTEM_MODULES_FOLDER: &str = r"system32\WindowsPowerShell\v1.0\Modules";
