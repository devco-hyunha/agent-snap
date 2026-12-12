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
