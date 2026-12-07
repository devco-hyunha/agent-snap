//! 영어 웹 읽기 도구 문구. 도구·스키마가 모델에 넘기는 사람 문구만 둠.

/// `web_fetch` 도구 설명. "로컬 먼저, 웹은 나중" 유도를 함께 밝힘.
pub const WEB_FETCH_DESCRIPTION: &str =
    "Reads the body text of one http or https URL. Search locally first, web later";

/// `web_fetch` 스키마의 `url` 설명.
pub const WEB_SCHEMA_URL: &str = "http or https URL to read";

/// `web_fetch` 스키마의 `max_bytes` 설명.
pub const WEB_SCHEMA_MAX_BYTES: &str = "Max body bytes to read (default 50 KiB)";

/// 본문이 텍스트가 아니어서 읽지 못한 안내.
pub const WEB_NOT_TEXT: &str = "The response body is not text, so it was not read";

/// 주소를 읽지 못한 안내.
pub const WEB_FETCH_FAILED: &str = "Failed to read the body";

/// `web_write` 도구 설명. 업로드는 승인 규칙을 지난다고 함께 밝힘.
pub const WEB_WRITE_DESCRIPTION: &str =
    "Uploads a file from the working folder to an internet URL. The approval rules run before it";

/// `web_write` 스키마의 `url` 설명.
pub const WEB_SCHEMA_URL_WRITE: &str = "http or https URL to upload to";

/// `web_write` 스키마의 `path` 설명.
pub const WEB_SCHEMA_PATH: &str = "File path to upload (inside the working folder)";

/// 주소를 업로드하지 못한 안내.
pub const WEB_UPLOAD_FAILED: &str = "Failed to upload to the URL";

/// 업로드 성공 안내.
pub const WEB_UPLOAD_DONE: &str = "Sent the upload to the URL";

/// `web_search` 도구 설명. "언제 쓰지 말지"와 "로컬 먼저, 웹은 나중" 유도를 함께 밝힘.
pub const WEB_SEARCH_DESCRIPTION: &str = "Searches the web and returns one-line summaries (title, link, snippet). Use only when the data is not in local files or search results. Search locally first, web later. Do not use it for file contents, code, or anything findable locally. Calls beyond the limit are rejected";

/// `web_search` 스키마의 `query` 설명.
pub const WEB_SEARCH_SCHEMA_QUERY: &str = "Web search query string";

/// `web_search` 스키마의 `max_results` 설명.
pub const WEB_SEARCH_SCHEMA_MAX_RESULTS: &str = "Max search results to return (default 5)";

/// 웹 검색을 쓸 수 없는 안내(설정 비움).
pub const WEB_SEARCH_UNAVAILABLE: &str = "Web search is not available";

/// 웹 검색 호출 상한 초과 거부 문구.
pub const WEB_SEARCH_LIMIT_EXCEEDED: &str =
    "Web search call limit exceeded. Use another tool such as local search";

/// 웹 검색 요청 실패 문구.
pub const WEB_SEARCH_FAILED: &str = "Failed to get web search results";

/// 웹 검색 결과 없음 문구.
pub const WEB_SEARCH_NO_RESULTS: &str = "No search results";

/// 웹 검색 결과 한 줄 형식의 타이틀 표시.
pub const WEB_SEARCH_TITLE_MARK: &str = "title";

/// 웹 검색 결과 한 줄 형식의 링크 표시.
pub const WEB_SEARCH_LINK_MARK: &str = "link";

/// 웹 검색 결과 한 줄 형식의 요약 표시.
pub const WEB_SEARCH_SNIPPET_MARK: &str = "snippet";
