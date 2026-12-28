//! 한국어 대화형 표시 문구. 스트림 표시·취소·승인 프롬프트·슬래시 커맨드만 둠.

/// 생각 표시 앞머리. 생각 조각을 뒤에 붙임.
pub const CHAT_REASONING_MARK: &str = "생각";

/// 턴 취소 표시 문구. 현재 턴의 스트림만 끊고 대화 기록은 남았음을 밝힘.
pub const CHAT_TURN_CANCELLED: &str = "현재 턴을 취소했습니다. 대화 기록은 남습니다";

/// 승인 프롬프트 제목 문구.
pub const CHAT_APPROVAL_TITLE: &str = "승인 필요";

/// 승인 프롬프트 이유 표시 문구. 이유 한 줄을 뒤에 붙임.
pub const CHAT_APPROVAL_REASON_LABEL: &str = "이유";

/// 승인 프롬프트 작업 폴더 표시 문구. 경로를 뒤에 붙임.
pub const CHAT_APPROVAL_WORKING_DIR_LABEL: &str = "작업 폴더";

/// 승인 프롬프트 선택지 표시 문구. 선택지를 뒤에 붙임.
pub const CHAT_APPROVAL_CHOICES_LABEL: &str = "선택지";

/// 승인 프롬프트 선택지 한 번만 문구.
pub const CHAT_APPROVAL_ONCE: &str = "한 번만 승인";

/// 승인 프롬프트 선택지 이번 세션 문구.
pub const CHAT_APPROVAL_SESSION: &str = "이번 세션은 허용";

/// 승인 프롬프트 선택지 거부 문구.
pub const CHAT_APPROVAL_REJECT: &str = "거부";

/// 슬래시 커맨드 목록 제목 문구.
pub const CHAT_COMMANDS_TITLE: &str = "사용할 수 있는 커맨드";

/// `/models` 설정 모델 목록 제목 문구.
pub const CHAT_MODELS_CONFIG_TITLE: &str = "설정 모델";

/// `/models` 엔드포인트 조회 목록 제목 문구.
pub const CHAT_MODELS_ENDPOINT_TITLE: &str = "엔드포인트 조회 모델";

/// `/models` 엔드포인트 조회 실패 이유 문구. 이유를 뒤에 붙임.
pub const CHAT_MODELS_ENDPOINT_FAILED: &str = "엔드포인트 모델 목록을 읽지 못했습니다";

/// 모델 교체 성공 표시 문구. 모델 이름을 뒤에 붙임.
pub const CHAT_MODEL_SWITCHED: &str = "모델을 바꿨습니다. 다음 요청부터 새 모델로 보냅니다";

/// 모델 교체 실패 문구. 지정한 이름과 후보 목록을 뒤에 붙임.
pub const CHAT_MODEL_SWITCH_FAILED: &str = "바꿀 모델 이름을 찾을 수 없습니다";

/// 오타 커맨드 표시 문구. 자리: 쓴 이름, 후보 목록(구분자 포함). 형식 전체가 언어별 값.
pub const CHAT_COMMAND_UNKNOWN: &str =
    "알 수 없는 커맨드입니다: {}. 사용할 수 있는 커맨드 후보: {}";

/// 미제공(실행 불가) 커맨드 표시 문구. 자리: 커맨드 이름.
pub const CHAT_COMMAND_NOT_AVAILABLE: &str = "지금 쓸 수 없는 커맨드입니다: {}";

/// 커맨드 실행 실패 표시 문구. 자리: 실패 이유.
pub const CHAT_COMMAND_FAILED: &str = "커맨드를 실행하지 못했습니다: {}";

/// 응답 중 큐잉 대기 표시 문구. 자리: 대기 개수.
pub const CHAT_COMMAND_QUEUED: &str = "현재 응답이 끝난 뒤 순서대로 실행합니다 (대기 {}개)";

/// 조회성 명령 즉시 실행 표시 문구.
pub const CHAT_COMMAND_INQUIRY_NOW: &str = "조회 명령이라 지금 실행합니다";

/// `/help` 목록 항목 한 줄 표시 문구. 자리: 커맨드 이름(접두 포함), 설명.
pub const CHAT_COMMAND_ENTRY: &str = "커맨드: /{} — {}";

/// `/compact` 실행 실패 표시 문구. 자리: 실패 이유 문구(로케일 키 값).
pub const CHAT_COMPACT_FAILED: &str = "압축을 실행하지 못했습니다: {}";

/// `/compact` 실행 성공 표시 문구. 잘린 도구 결과 수를 뒤에 붙임.
pub const CHAT_COMPACT_PRUNED: &str = "오래된 도구 출력을 {}개 잘라냈습니다";

/// 상태 라인 문구. 자리: 모델 이름, 사용률 %, 창 한도(분모) 토큰 수. 형식 전체가 언어별 값.
pub const CHAT_STATUS_LINE: &str = "{} — 컨텍스트 {}% ({}/{})";

/// 상태 라인 임계 경고 표시 문구. 사용률이 임계치를 넘었을 때 뒤에 붙임.
pub const CHAT_STATUS_LINE_THRESHOLD_WARNING: &str = " — 임계치 도달, 압축 대상";

/// 지시 색인 토글 상태 표시 문구. 자리: 켜짐 여부 문구, 출처 층 문구. 형식 전체가 언어별 값.
pub const CHAT_INSTRUCTION_TOGGLE_STATE: &str = "지시 색인 {} (출처: {})";

/// 지시 색인 켜짐 문구.
pub const CHAT_INSTRUCTION_TOGGLE_ON: &str = "켜짐";

/// 지시 색인 꺼짐 문구.
pub const CHAT_INSTRUCTION_TOGGLE_OFF: &str = "꺼짐";

/// 지시 색인 출처 층 문구. 파일(기본값) 층.
pub const CHAT_INSTRUCTION_TOGGLE_SOURCE_FILE: &str = "파일 기본값";

/// 지시 색인 출처 층 문구. 세션(강제) 층.
pub const CHAT_INSTRUCTION_TOGGLE_SOURCE_SESSION: &str = "세션 강제";

/// 지시 색인 주입 행 접두 문구. `{}` 자리에 파일 경로.
pub const CHAT_INSTRUCTION_CONNECT_ROW_MARK: &str = "지시 파일: {}";

/// `/help` 설명: 모델 목록 조회·교체.
pub const CHAT_HELP_MODELS: &str = "모델 목록 조회 또는 인자로 모델 교체";

/// `/help` 설명: 세션 목록 조회.
pub const CHAT_HELP_SESSIONS: &str = "저장된 세션 목록 조회";

/// `/help` 설명: 세션 전환.
pub const CHAT_HELP_SESSION: &str = "지정한 세션으로 전환";

/// `/help` 설명: 대화 압축.
pub const CHAT_HELP_COMPACT: &str = "현재 세션 대화 이력 압축";

/// `/help` 설명: 커맨드 안내.
pub const CHAT_HELP_HELP: &str = "사용 가능한 커맨드 목록 표시";

/// `/help` 설명: 계획 모드 토글.
pub const CHAT_HELP_PLAN: &str = "계획 모드 전환 (/plan [on|off])";

/// 대화형 승인 입력 프롬프트 문구.
pub const CHAT_APPROVAL_INPUT_PROMPT: &str = "선택 (1: 한 번만, 2: 이번 세션, 그 외: 거부): ";

/// 대화형 세션 이어 가기 실패 문구.
pub const CHAT_RESUME_FAILED: &str = "세션을 이어 갈 수 없습니다";

/// 대화형 세션 파일 생성 실패 문구.
pub const CHAT_SESSION_CREATE_FAILED: &str = "세션 파일을 만들 수 없습니다";
