//! 웹 검색 도구 상수. 도구 이름·상한·설정 칸 이름만 둠. 주소 값은 코드에 두지 않음.

/// 웹 검색 도구 이름. 등록 목록 조회 키.
pub const WEB_SEARCH_TOOL_NAME: &str = "web_search";

/// 웹 검색 호출 상한. 넘기면 코드가 거부한다.
pub const WEB_SEARCH_CALL_LIMIT: usize = 2;

/// 웹 검색 결과 개수 기본 상한.
pub const WEB_SEARCH_DEFAULT_RESULTS: usize = 5;

/// 검색 블록의 외부 검색 서비스 키 칸 이름.
pub const SEARCH_KEY_KEY: &str = "key";
