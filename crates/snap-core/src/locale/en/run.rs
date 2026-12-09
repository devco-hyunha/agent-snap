//! 영어 `run_command`·승인 문구. 도구와 승인 게이트가 모델에 넘기는 사람 문구만 둠.

/// 승인 요청 동작 단위 문구. 명령 실행을 밝힘.
pub const APPROVAL_ACTION_COMMAND: &str = "Command execution";

/// 승인 통과 문구. 승인자가 승인을 주었음을 밝힘.
pub const APPROVAL_APPROVED: &str = "The approver approved it";

/// 승인자 거부 문구. 승인자가 승인을 거부했음을 밝힘.
pub const APPROVAL_REJECTED: &str = "The approver rejected it";

/// 승인 기한 만료 문구. 승인자 응답이 기한을 넘겼음을 밝힘.
pub const APPROVAL_EXPIRED: &str = "Approval response deadline passed, so it was rejected";

/// 승인자 미주입 문구. 승인자가 없어 즉시 거부했음을 밝힘.
pub const APPROVAL_MISSING: &str = "No approver was injected, so it was rejected immediately";

/// 승인 취소 문구. 루프 취소를 받아 승인이 중단됐음을 밝힘.
pub const APPROVAL_CANCELLED: &str = "Cancelled, so approval stopped";

/// `run_command` 스키마의 `command` 설명.
pub const RUN_COMMAND_SCHEMA_COMMAND: &str = "Shell command string to run in the working folder";

/// `run_command` 스키마의 `working_dir` 설명.
pub const RUN_COMMAND_SCHEMA_WORKING_DIR: &str =
    "Folder to run in (defaults to the working folder)";

/// `run_command` 스키마의 `background` 설명. 참이면 백그라운드 전환 조건 중 하나.
pub const RUN_COMMAND_SCHEMA_BACKGROUND: &str =
    "Ask for background transition. Only the three conditions can switch it";

/// `run_command` 실행 시작 실패 문구. 명령 문자열을 뒤에 붙임.
pub const RUN_COMMAND_FAILED: &str = "Failed to start the command";

/// `run_command` 결과에 붙이는 종료 코드 표시 문구. 코드를 뒤에 붙임.
pub const RUN_COMMAND_STATUS_MARK: &str = "Exit code";

/// `run_command` 실행 기한 초과 표시 문구. 백그라운드 전환 표시로 넘김.
pub const RUN_COMMAND_EXPIRED: &str = "Run deadline passed, background transition";

/// `run_command` 백그라운드 전환 표시 문구. 식별자를 뒤에 붙임.
pub const RUN_COMMAND_BACKGROUND_MARK: &str = "Moved to background";

/// `run_command` 명령 중단 표시 문구. 루프 취소를 받아 트리를 끝냄.
pub const RUN_COMMAND_CANCELLED: &str = "Command stopped";

/// `run_command` 트리 종료 실패 문구. 트리를 끝내지 못했음을 밝힘.
pub const RUN_COMMAND_KILL_FAILED: &str = "Failed to end the command process tree";

/// 백그라운드 주기 점검 결과 표시 문구. 식별자·상태를 뒤에 붙임.
pub const WAKE_CHECK_MARK: &str = "Background check";
