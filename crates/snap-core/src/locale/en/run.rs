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

/// 검증 명령 성공 표시 문구. 종료 코드와 출력을 뒤에 붙임.
pub const RUN_VERIFY_SUCCESS: &str = "Verification passed";

/// 검증 명령 실패 표시 문구. 종료 코드와 실패 이유를 뒤에 붙임.
pub const RUN_VERIFY_FAILED: &str = "Verification failed";

/// 검증 명령 거부 문구. 승인 규칙이 허락하지 않아 실행하지 않음을 밝힘.
pub const RUN_VERIFY_REJECTED: &str = "The verification command was rejected by rule";

/// 검증 명령 시작 실패 문구. 셸 스폰에 실패했음을 밝힘.
pub const RUN_VERIFY_SPAWN_FAILED: &str = "Could not start the verification command";

/// 검증 명령 트리 종료 실패 문구. 트리를 끝내지 못했음을 밝힘.
pub const RUN_VERIFY_KILL_FAILED: &str = "Failed to end the verification command tree";

/// 사용법 안내 문구. 인자 형식이 맞지 않을 때 씀.
pub const RUN_USAGE: &str = "Usage: snap run \"<task>\" [--model <name>] [--verify \"<command>\"] [--auto-approve] | snap chat [--model <name>] [--auto-approve] | snap server | snap ui [path]";

/// 데스크톱 앱 실행 파일 미발견 문구. 파일 이름을 뒤에 붙임.
pub const UI_APP_NOT_FOUND: &str = "Could not find the desktop app binary";

/// 데스크톱 앱 실행 실패 문구. 오류 원인을 뒤에 붙임.
pub const UI_LAUNCH_FAILED: &str = "Could not launch the desktop app";

/// 설정 파일이 없을 때 문구. 설정 폴더 경로를 뒤에 붙임.
pub const RUN_CONFIG_MISSING: &str = "Cannot read the config file";

/// 런타임 생성 실패 문구.
pub const RUN_RUNTIME_BUILD_FAILED: &str = "Could not create the runtime";

/// 지정한 모델 이름이 목록에 없을 때 문구. 이름과 후보 목록을 뒤에 붙임.
pub const RUN_MODEL_NOT_FOUND: &str = "The requested model name is not in the list";

/// 후보 모델 이름 목록 표시 문구. 목록을 뒤에 붙임.
pub const RUN_MODEL_CANDIDATES: &str = "available models";

/// 모델 목록이 비어 있을 때 문구.
pub const RUN_MODEL_LIST_EMPTY: &str = "No model is available in settings (model list is empty)";

/// 승인 규칙 파일을 읽지 못했을 때 문구. 설정 폴더 경로를 뒤에 붙임.
pub const RUN_RULES_READ_FAILED: &str = "Cannot read the approval rules file";

/// 헬스 대기 시간 초과 문구. 대기한 초를 뒤에 붙임.
pub const RUN_HEALTH_TIMEOUT: &str = "Endpoint health wait timed out";

/// 헬스 대기 취소 문구.
pub const RUN_HEALTH_CANCELLED: &str = "Health wait was cancelled";

/// 서버 진입 설정 실패 문구. 설정 파일 읽기 실패 이유를 뒤에 붙임.
pub const SERVER_CONFIG_FAILED: &str = "Cannot read the server config";

/// 서버 진입 구동 표시 문구. 리스너 주소와 전송 방식을 뒤에 붙임.
pub const SERVER_STARTED: &str = "The server is running";

/// 서버 런타임 생성 실패 문구.
pub const SERVER_RUNTIME_BUILD_FAILED: &str = "Could not create the server runtime";
