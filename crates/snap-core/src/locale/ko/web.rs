//! 한국어 웹 읽기 도구 문구. 도구·스키마가 모델에 넘기는 사람 문구만 둠.

/// `web_fetch` 도구 설명. "로컬 먼저, 웹은 나중" 유도를 함께 밝힘.
pub const WEB_FETCH_DESCRIPTION: &str =
    "http·https 주소 하나의 본문 텍스트를 읽음. 로컬 검색을 먼저 쓰고 웹은 나중에 씀";

/// `web_fetch` 스키마의 `url` 설명.
pub const WEB_SCHEMA_URL: &str = "읽을 http·https 주소";

/// `web_fetch` 스키마의 `max_bytes` 설명.
pub const WEB_SCHEMA_MAX_BYTES: &str = "읽을 본문 바이트 상한(기본 50KiB)";

/// 본문이 텍스트가 아니어서 읽지 못한 안내.
pub const WEB_NOT_TEXT: &str = "응답 본문이 텍스트가 아니라 읽지 않았습니다";

/// 주소를 읽지 못한 안내.
pub const WEB_FETCH_FAILED: &str = "본문을 읽을 수 없습니다";

/// `web_write` 도구 설명. 업로드는 승인 규칙을 지난다고 함께 밝힘.
pub const WEB_WRITE_DESCRIPTION: &str =
    "작업 폴더 안 파일을 인터넷 주소로 저장(업로드)함. 실행 전에 승인 규칙을 지남";

/// `web_write` 스키마의 `url` 설명.
pub const WEB_SCHEMA_URL_WRITE: &str = "업로드할 http·https 주소";

/// `web_write` 스키마의 `path` 설명.
pub const WEB_SCHEMA_PATH: &str = "업로드할 파일 경로(작업 폴더 안)";

/// 주소를 업로드하지 못한 안내.
pub const WEB_UPLOAD_FAILED: &str = "주소에 업로드할 수 없습니다";

/// 업로드 성공 안내.
pub const WEB_UPLOAD_DONE: &str = "주소에 업로드를 보냈습니다";

/// `web_search` 도구 설명. "언제 쓰지 말지"와 "로컬 먼저, 웹은 나중" 유도를 함께 밝힘.
pub const WEB_SEARCH_DESCRIPTION: &str = "웹에서 검색 질의로 한 줄 요약 목록(타이틀·링크·요약)을 찾음. 내 데이터(파일·로컬 검색 결과)에 없는 정보일 때만 씀. 로컬 검색을 먼저 쓰고 웹은 나중에 씀. 파일 내용·코드·로컬에서 찾을 수 있는 질문에는 쓰지 않음. 호출 상한을 넘기면 거부됨";

/// `web_search` 스키마의 `query` 설명.
pub const WEB_SEARCH_SCHEMA_QUERY: &str = "웹 검색 질의 문자열";

/// `web_search` 스키마의 `max_results` 설명.
pub const WEB_SEARCH_SCHEMA_MAX_RESULTS: &str = "받을 검색 결과 개수 상한(기본 5)";

/// 웹 검색을 쓸 수 없는 안내(설정 비움).
pub const WEB_SEARCH_UNAVAILABLE: &str = "웹 검색을 쓸 수 없습니다";

/// 웹 검색 호출 상한 초과 거부 문구.
pub const WEB_SEARCH_LIMIT_EXCEEDED: &str =
    "웹 검색 호출 상한을 넘겼습니다. 다른 도구(로컬 검색)를 쓰세요";

/// 웹 검색 요청 실패 문구.
pub const WEB_SEARCH_FAILED: &str = "웹 검색 결과를 받을 수 없습니다";

/// 웹 검색 결과 없음 문구.
pub const WEB_SEARCH_NO_RESULTS: &str = "검색 결과가 없습니다";

/// 웹 검색 결과 한 줄 형식의 타이틀 표시.
pub const WEB_SEARCH_TITLE_MARK: &str = "타이틀";

/// 웹 검색 결과 한 줄 형식의 링크 표시.
pub const WEB_SEARCH_LINK_MARK: &str = "링크";

/// 웹 검색 결과 한 줄 형식의 요약 표시.
pub const WEB_SEARCH_SNIPPET_MARK: &str = "요약";
