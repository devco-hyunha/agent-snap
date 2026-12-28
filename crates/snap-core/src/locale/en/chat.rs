//! 영어 대화형 표시 문구. 스트림 표시·취소·승인 프롬프트·슬래시 커맨드만 둠.

/// 생각 표시 앞머리. 생각 조각을 뒤에 붙임.
pub const CHAT_REASONING_MARK: &str = "thinking";

/// 턴 취소 표시 문구. 현재 턴의 스트림만 끊고 대화 기록은 남았음을 밝힘.
pub const CHAT_TURN_CANCELLED: &str =
    "The current turn was cancelled and the conversation record is kept";

/// 승인 프롬프트 제목 문구.
pub const CHAT_APPROVAL_TITLE: &str = "Approval needed";

/// 승인 프롬프트 이유 표시 문구. 이유 한 줄을 뒤에 붙임.
pub const CHAT_APPROVAL_REASON_LABEL: &str = "Reason";

/// 승인 프롬프트 작업 폴더 표시 문구. 경로를 뒤에 붙임.
pub const CHAT_APPROVAL_WORKING_DIR_LABEL: &str = "Working folder";

/// 승인 프롬프트 선택지 표시 문구. 선택지를 뒤에 붙임.
pub const CHAT_APPROVAL_CHOICES_LABEL: &str = "Choices";

/// 승인 프롬프트 선택지 한 번만 문구.
pub const CHAT_APPROVAL_ONCE: &str = "Approve once";

/// 승인 프롬프트 선택지 이번 세션 문구.
pub const CHAT_APPROVAL_SESSION: &str = "Allow for this session";

/// 승인 프롬프트 선택지 거부 문구.
pub const CHAT_APPROVAL_REJECT: &str = "Reject";

/// 슬래시 커맨드 목록 제목 문구.
pub const CHAT_COMMANDS_TITLE: &str = "Available commands";

/// `/models` 설정 모델 목록 제목 문구.
pub const CHAT_MODELS_CONFIG_TITLE: &str = "Configured models";

/// `/models` 엔드포인트 조회 목록 제목 문구.
pub const CHAT_MODELS_ENDPOINT_TITLE: &str = "Endpoint models";

/// `/models` 엔드포인트 조회 실패 이유 문구. 이유를 뒤에 붙임.
pub const CHAT_MODELS_ENDPOINT_FAILED: &str = "The endpoint model list could not be read";

/// 모델 교체 성공 표시 문구. 모델 이름을 뒤에 붙임.
pub const CHAT_MODEL_SWITCHED: &str = "Model switched. The next request uses the new model";

/// 모델 교체 실패 문구. 지정한 이름과 후보 목록을 뒤에 붙임.
pub const CHAT_MODEL_SWITCH_FAILED: &str = "The model name to switch to is not in the list";

/// 오타 커맨드 표시 문구. 자리: 쓴 이름, 후보 목록(구분자 포함). 형식 전체가 언어별 값.
pub const CHAT_COMMAND_UNKNOWN: &str = "Unknown command: {}. Available command candidates: {}";

/// 미제공(실행 불가) 커맨드 표시 문구. 자리: 커맨드 이름.
pub const CHAT_COMMAND_NOT_AVAILABLE: &str = "This command is not available right now: {}";

/// 커맨드 실행 실패 표시 문구. 자리: 실패 이유.
pub const CHAT_COMMAND_FAILED: &str = "The command could not be run: {}";

/// 응답 중 큐잉 대기 표시 문구. 자리: 대기 개수.
pub const CHAT_COMMAND_QUEUED: &str =
    "It will run in order after the current response finishes ({} queued)";

/// 조회성 명령 즉시 실행 표시 문구.
pub const CHAT_COMMAND_INQUIRY_NOW: &str = "Lookup commands run right away";

/// `/help` 목록 항목 한 줄 표시 문구. 자리: 커맨드 이름(접두 포함), 설명.
pub const CHAT_COMMAND_ENTRY: &str = "command: /{} — {}";

/// `/compact` 실행 실패 표시 문구. 자리: 실패 이유 문구(로케일 키 값).
pub const CHAT_COMPACT_FAILED: &str = "Compaction could not be run: {}";

/// `/compact` 실행 성공 표시 문구. 잘린 도구 결과 수를 뒤에 붙임.
pub const CHAT_COMPACT_PRUNED: &str = "Pruned {} old tool outputs";

/// 상태 라인 문구. 자리: 모델 이름, 사용률 %, 창 한도(분모) 토큰 수. 형식 전체가 언어별 값.
pub const CHAT_STATUS_LINE: &str = "{} — context {}% ({}/{})";

/// 상태 라인 임계 경고 표시 문구. 사용률이 임계치를 넘었을 때 뒤에 붙임.
pub const CHAT_STATUS_LINE_THRESHOLD_WARNING: &str = " — threshold reached, compaction due";

/// 지시 색인 토글 상태 표시 문구. 자리: 켜짐 여부 문구, 출처 층 문구. 형식 전체가 언어별 값.
pub const CHAT_INSTRUCTION_TOGGLE_STATE: &str = "Instruction index {} (source: {})";

/// 지시 색인 켜짐 문구.
pub const CHAT_INSTRUCTION_TOGGLE_ON: &str = "on";

/// 지시 색인 꺼짐 문구.
pub const CHAT_INSTRUCTION_TOGGLE_OFF: &str = "off";

/// 지시 색인 출처 층 문구. 파일(기본값) 층.
pub const CHAT_INSTRUCTION_TOGGLE_SOURCE_FILE: &str = "file default";

/// 지시 색인 출처 층 문구. 세션(강제) 층.
pub const CHAT_INSTRUCTION_TOGGLE_SOURCE_SESSION: &str = "session override";

/// 지시 색인 주입 행 접두 문구. `{}` 자리에 파일 경로.
pub const CHAT_INSTRUCTION_CONNECT_ROW_MARK: &str = "Instruction file: {}";

/// `/help` 설명: 모델 목록 조회·교체.
pub const CHAT_HELP_MODELS: &str = "List models or switch to the given model";

/// `/help` 설명: 세션 목록 조회.
pub const CHAT_HELP_SESSIONS: &str = "List saved sessions";

/// `/help` 설명: 세션 전환.
pub const CHAT_HELP_SESSION: &str = "Switch to the given session";

/// `/help` 설명: 대화 압축.
pub const CHAT_HELP_COMPACT: &str = "Compact the current session history";

/// `/help` 설명: 커맨드 안내.
pub const CHAT_HELP_HELP: &str = "Show available commands";

/// `/help` 설명: 계획 모드 토글.
pub const CHAT_HELP_PLAN: &str = "Toggle plan mode (/plan [on|off])";

/// 대화형 승인 입력 프롬프트 문구.
pub const CHAT_APPROVAL_INPUT_PROMPT: &str = "Choice (1: once, 2: session, other: reject): ";

/// 대화형 세션 이어 가기 실패 문구.
pub const CHAT_RESUME_FAILED: &str = "Could not resume the session";

/// 대화형 세션 파일 생성 실패 문구.
pub const CHAT_SESSION_CREATE_FAILED: &str = "Could not create the session file";
