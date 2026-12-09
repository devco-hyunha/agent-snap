//! 파일 도구 인자 키 이름. 도구 스키마와 인자 읽기가 쓰는 키 이름만 둠.

/// 파일 경로 인자 키.
pub const PATH_KEY: &str = "path";

/// 읽기 시작 줄 인자 키.
pub const OFFSET_KEY: &str = "offset";

/// 읽을 줄 수 인자 키.
pub const LIMIT_KEY: &str = "limit";

/// 글자 형식 호출 글자의 도구 이름 칸.
pub const TOOL_CALL_NAME_KEY: &str = "tool";

/// 글자 형식 호출 글자의 인자 칸.
pub const TOOL_CALL_PARAMS_KEY: &str = "params";

/// 파일 본문에 쓸 내용 인자 키.
pub const CONTENT_KEY: &str = "content";

/// 찾아 바꿀 문자열 인자 키.
pub const OLD_KEY: &str = "old_string";

/// 바꿀 문자열 인자 키.
pub const NEW_KEY: &str = "new_string";

/// 검색 패턴 인자 키.
pub const PATTERN_KEY: &str = "pattern";

/// 파일당 매치 줄 상한 인자 키.
pub const MAX_MATCHES_KEY: &str = "max_matches";

/// 출력 줄 길이 상한 인자 키.
pub const MAX_COLUMNS_KEY: &str = "max_columns";

/// 파일당 읽는 바이트 상한 인자 키.
pub const MAX_BYTES_KEY: &str = "max_bytes";

/// 읽을 주소 인자 키.
pub const URL_KEY: &str = "url";

/// 셸 명령 문자열 인자 키.
pub const COMMAND_KEY: &str = "command";

/// 웹 검색 질의 인자 키.
pub const QUERY_KEY: &str = "query";

/// 웹 검색 결과 개수 상한 인자 키.
pub const MAX_RESULTS_KEY: &str = "max_results";

/// `execute` 스크립트 문자열 인자 키.
pub const SCRIPT_KEY: &str = "script";

/// 명령 실행 기준 폴더 인자 키.
pub const WORKING_DIR_KEY: &str = "working_dir";

/// 심볼 이름 인자 키. `find_symbol`·`find_refs`·`find_declaration`·`replace_symbol`·`rename_symbol`이 씀.
pub const SYMBOL_KEY: &str = "symbol";

/// 새 심볼 이름 인자 키. `rename_symbol`이 씀.
pub const NEW_NAME_KEY: &str = "new_name";

/// 새 코드 본문 인자 키. `replace_symbol`이 씀.
pub const REPLACEMENT_KEY: &str = "replacement";

/// 최소 심각도 인자 키. `file_diagnostics`가 씀.
pub const MIN_SEVERITY_KEY: &str = "min_severity";

/// 표시 항목 수 상한 인자 키. `file_symbols`·`file_diagnostics`가 씀.
pub const MAX_ITEMS_KEY: &str = "max_items";

/// 심볼 종류 이름 인자 키. `find_symbol`이 걸러낼 때 씀.
pub const SYMBOL_KIND_KEY: &str = "kind";
