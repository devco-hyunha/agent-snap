//! 요청 본문·헤더 키 이름.

/// 요청 본문 모델 식별 키.
pub const BODY_MODEL_KEY: &str = "model";

/// 요청 본문 메시지 목록 키.
pub const BODY_MESSAGES_KEY: &str = "messages";

/// 요청 본문 메시지 역할 키.
pub const BODY_ROLE_KEY: &str = "role";

/// 요청 본문 메시지 본문 키.
pub const BODY_CONTENT_KEY: &str = "content";

/// 요청 본문 어시스턴트 도구 호출 목록 키.
pub const BODY_TOOL_CALLS_KEY: &str = "tool_calls";

/// 요청 본문 도구 결과 호출 식별자 키.
pub const BODY_TOOL_CALL_ID_KEY: &str = "tool_call_id";

/// 요청 본문 도구 호출 함수 객체 키.
pub const BODY_FUNCTION_KEY: &str = "function";

/// 요청 본문 도구 호출 종류 값.
pub const BODY_FUNCTION_TYPE: &str = "function";

/// 요청 본문 도구 호출 함수 이름 키.
pub const BODY_NAME_KEY: &str = "name";

/// 요청 본문 도구 호출 인자 문자열 키.
pub const BODY_ARGUMENTS_KEY: &str = "arguments";

/// 요청 본문 도구 목록 키.
pub const BODY_TOOLS_KEY: &str = "tools";

/// 요청 본문 온도 키.
pub const BODY_TEMPERATURE_KEY: &str = "temperature";

/// 요청 본문 상위 확률 합계 키.
pub const BODY_TOP_P_KEY: &str = "top_p";

/// 요청 본문 생성 최대 토큰 수 키.
pub const BODY_MAX_TOKENS_KEY: &str = "max_tokens";

/// 요청 본문 스트리밍 표시 키. 항상 참으로 넣음.
pub const BODY_STREAM_KEY: &str = "stream";

/// 생각 강도를 한 필드로 넣을 때 키.
pub const REASONING_EFFORT_KEY: &str = "reasoning_effort";

/// OpenRouter가 쓰는 생각 객체 키.
pub const REASONING_OBJECT_KEY: &str = "reasoning";

/// OpenRouter 생각 객체 안의 강도 키.
pub const REASONING_EFFORT_INNER_KEY: &str = "effort";

/// `off` 대신 본문에 담는 강도 값.
pub const REASONING_VALUE_OFF: &str = "none";

/// 본문에 담는 강도 값. 설정 값과 같은 이름.
pub const REASONING_VALUE_LOW: &str = "low";

/// 본문에 담는 강도 값. 설정 값과 같은 이름.
pub const REASONING_VALUE_MEDIUM: &str = "medium";

/// 본문에 담는 강도 값. 설정 값과 같은 이름.
pub const REASONING_VALUE_HIGH: &str = "high";

/// 인증 헤더 이름.
pub const AUTH_HEADER: &str = "authorization";

/// 인증 헤더 값의 형식 접두.
pub const AUTH_SCHEME: &str = "Bearer";

/// 채팅 completions 경로 조각.
pub const CHAT_COMPLETIONS_PATH: &str = "chat/completions";

/// 모델 목록 경로 조각.
pub const MODELS_PATH: &str = "models";

/// OpenAI 호환 버전 경로 조각. 주소에 없는 경우 한 번만 붙임.
pub const VERSION_PATH: &str = "v1";

/// 경로 조각을 붙일 때 쓰는 구분 문자.
pub const PATH_SEPARATOR: char = '/';

/// 모델 목록 응답의 최상위 배열 키.
pub const DATA_KEY: &str = "data";

/// 모델 목록 `data` 항목의 식별 키.
pub const ID_KEY: &str = "id";

/// 도구 결과 메시지에 남기는 호출 id 표시 키.
/// `ChatMessage`에 id 칸이 없어 본문 앞줄에 붙임.
pub const TOOL_CALL_ID_KEY: &str = "tool_call_id:";

/// 웹 검색 요청 본문 질의 키.
pub const BODY_QUERY_KEY: &str = "q";

/// 웹 검색 요청 본문 결과 개수 키.
pub const BODY_LIMIT_KEY: &str = "limit";

/// 셀프호스트 검색 응답 결과 목록 키.
pub const SEARCH_RESULTS_KEY: &str = "results";

/// 검색 결과 항목 제목 키.
pub const SEARCH_TITLE_KEY: &str = "title";

/// 검색 결과 항목 링크 키.
pub const SEARCH_LINK_KEY: &str = "url";

/// 검색 결과 항목 요약 키.
pub const SEARCH_SNIPPET_KEY: &str = "snippet";
