//! 한국어 `run_command`·승인 문구. 도구와 승인 게이트가 모델에 넘기는 사람 문구만 둠.

/// 승인 요청 동작 단위 문구. 명령 실행을 밝힘.
pub const APPROVAL_ACTION_COMMAND: &str = "명령 실행";

/// 승인 통과 문구. 승인자가 승인을 주었음을 밝힘.
pub const APPROVAL_APPROVED: &str = "승인자가 승인했습니다";

/// 승인자 거부 문구. 승인자가 승인을 거부했음을 밝힘.
pub const APPROVAL_REJECTED: &str = "승인자가 거부했습니다";

/// 승인 기한 만료 문구. 승인자 응답이 기한을 넘겼음을 밝힘.
pub const APPROVAL_EXPIRED: &str = "승인 응답 기한을 넘겨 거부했습니다";

/// 승인자 미주입 문구. 승인자가 없어 즉시 거부했음을 밝힘.
pub const APPROVAL_MISSING: &str = "승인자가 없어 즉시 거부했습니다";

/// 승인 취소 문구. 루프 취소를 받아 승인이 중단됐음을 밝힘.
pub const APPROVAL_CANCELLED: &str = "취소되어 승인이 중단되었습니다";

/// `run_command` 스키마의 `command` 설명.
pub const RUN_COMMAND_SCHEMA_COMMAND: &str = "작업 폴더에서 실행할 셸 명령 문자열";

/// `run_command` 스키마의 `working_dir` 설명.
pub const RUN_COMMAND_SCHEMA_WORKING_DIR: &str = "명령 실행 기준 폴더(생략하면 작업 폴더)";

/// `run_command` 스키마의 `background` 설명. 참이면 백그라운드 전환 조건 중 하나.
pub const RUN_COMMAND_SCHEMA_BACKGROUND: &str =
    "백그라운드 전환을 요청하면 참. 조건 3종(기한 초과 예측·명시·지시)일 때만 전환됨";

/// `run_command` 실행 시작 실패 문구. 명령 문자열을 뒤에 붙임.
pub const RUN_COMMAND_FAILED: &str = "명령을 시작할 수 없습니다";

/// `run_command` 결과에 붙이는 종료 코드 표시 문구. 코드를 뒤에 붙임.
pub const RUN_COMMAND_STATUS_MARK: &str = "종료 코드";

/// `run_command` 실행 기한 초과 표시 문구. 백그라운드 전환 표시로 넘김.
pub const RUN_COMMAND_EXPIRED: &str = "실행 기한을 넘겨 백그라운드 전환";

/// `run_command` 백그라운드 전환 표시 문구. 식별자를 뒤에 붙임.
pub const RUN_COMMAND_BACKGROUND_MARK: &str = "백그라운드로 옮김";

/// `run_command` 명령 중단 표시 문구. 루프 취소를 받아 트리를 끝냄.
pub const RUN_COMMAND_CANCELLED: &str = "명령을 중단함";

/// `run_command` 트리 종료 실패 문구. 트리를 끝내지 못했음을 밝힘.
pub const RUN_COMMAND_KILL_FAILED: &str = "명령 트리를 끝낼 수 없습니다";

/// 백그라운드 주기 점검 결과 표시 문구. 식별자·상태를 뒤에 붙임.
pub const WAKE_CHECK_MARK: &str = "백그라운드 점검";
