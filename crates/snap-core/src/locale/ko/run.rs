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

/// 검증 명령 성공 표시 문구. 종료 코드와 출력을 뒤에 붙임.
pub const RUN_VERIFY_SUCCESS: &str = "검증 성공";

/// 검증 명령 실패 표시 문구. 종료 코드와 실패 이유를 뒤에 붙임.
pub const RUN_VERIFY_FAILED: &str = "검증 실패";

/// 검증 명령 거부 문구. 승인 규칙이 허락하지 않아 실행하지 않음을 밝힘.
pub const RUN_VERIFY_REJECTED: &str = "승인 규칙이 허락하지 않아 검증 명령을 실행하지 않았습니다";

/// 검증 명령 시작 실패 문구. 셸 스폰에 실패했음을 밝힘.
pub const RUN_VERIFY_SPAWN_FAILED: &str = "검증 명령을 시작할 수 없습니다";

/// 검증 명령 트리 종료 실패 문구. 트리를 끝내지 못했음을 밝힘.
pub const RUN_VERIFY_KILL_FAILED: &str = "검증 명령 트리를 끝낼 수 없습니다";

/// 사용법 안내 문구. 인자 형식이 맞지 않을 때 씀.
pub const RUN_USAGE: &str = "사용법: snap run \"<과제>\" [--model <이름>] [--verify \"<명령>\"] [--auto-approve] | snap chat [--model <이름>] [--auto-approve] | snap server | snap ui [경로]";

/// 데스크톱 앱 실행 파일 미발견 문구. 파일 이름을 뒤에 붙임.
pub const UI_APP_NOT_FOUND: &str = "데스크톱 앱 실행 파일을 찾을 수 없습니다";

/// 데스크톱 앱 실행 실패 문구. 오류 원인을 뒤에 붙임.
pub const UI_LAUNCH_FAILED: &str = "데스크톱 앱을 실행할 수 없습니다";

/// 설정 파일이 없을 때 문구. 설정 폴더 경로를 뒤에 붙임.
pub const RUN_CONFIG_MISSING: &str = "설정 파일을 읽을 수 없습니다";

/// 런타임 생성 실패 문구.
pub const RUN_RUNTIME_BUILD_FAILED: &str = "실행 환경을 만들 수 없습니다";

/// 지정한 모델 이름이 목록에 없을 때 문구. 이름과 후보 목록을 뒤에 붙임.
pub const RUN_MODEL_NOT_FOUND: &str = "지정한 모델 이름을 찾을 수 없습니다";

/// 후보 모델 이름 목록 표시 문구. 목록을 뒤에 붙임.
pub const RUN_MODEL_CANDIDATES: &str = "후보 모델";

/// 모델 목록이 비어 있을 때 문구.
pub const RUN_MODEL_LIST_EMPTY: &str = "설정에서 고를 모델이 없습니다(모델 목록이 비어 있음)";

/// 승인 규칙 파일을 읽지 못했을 때 문구. 설정 폴더 경로를 뒤에 붙임.
pub const RUN_RULES_READ_FAILED: &str = "승인 규칙 파일을 읽을 수 없습니다";

/// 헬스 대기 시간 초과 문구. 대기한 초를 뒤에 붙임.
pub const RUN_HEALTH_TIMEOUT: &str = "엔드포인트 헬스 대기 시간 초과";

/// 헬스 대기 취소 문구.
pub const RUN_HEALTH_CANCELLED: &str = "헬스 대기가 취소되었습니다";

/// 서버 진입 설정 실패 문구. 설정 파일 읽기 실패 이유를 뒤에 붙임.
pub const SERVER_CONFIG_FAILED: &str = "서버 설정을 읽을 수 없습니다";

/// 서버 진입 구동 표시 문구. 리스너 주소와 전송 방식을 뒤에 붙임.
pub const SERVER_STARTED: &str = "서버를 구동했습니다";

/// 서버 런타임 생성 실패 문구.
pub const SERVER_RUNTIME_BUILD_FAILED: &str = "비동기 런타임에 실패했습니다";
