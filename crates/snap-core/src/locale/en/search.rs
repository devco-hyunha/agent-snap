//! 목록·검색 도구 문구. 목록·패널 검색이 모델에 넘기는 사람 문구만 둠.

/// `list_dir`·`glob`·`grep`의 `path` 인자 설명.
pub const SEARCH_SCHEMA_PATH: &str = "Start folder path (defaults to the working folder)";

/// `glob`·`grep`의 `pattern` 인자 설명.
pub const SEARCH_SCHEMA_PATTERN: &str =
    "Search pattern (glob uses * and ** strings, grep uses regex)";

/// `grep`의 `max_matches` 인자 설명.
pub const SEARCH_SCHEMA_MAX_MATCHES: &str = "Max matched lines per file";

/// `grep`의 `max_columns` 인자 설명.
pub const SEARCH_SCHEMA_MAX_COLUMNS: &str =
    "Max output line length (long lines show match counts only)";

/// `grep`의 `max_bytes` 인자 설명.
pub const SEARCH_SCHEMA_MAX_BYTES: &str = "Max bytes read per file";

/// `list_dir` 결과에 붙이는 고정 제외 안내.
pub const SEARCH_EXCLUDED_NOTE: &str = "Excluded: .git, target (hidden items are not shown)";

/// `list_dir` 결과에 붙이는 항목 수 안내. 항목 수를 뒤에 붙임.
pub const SEARCH_LIST_COUNT: &str = "Item count";

/// `list_dir` 결과에 붙이는 잘린 항목 수 안내. 항목 수를 뒤에 붙임.
pub const SEARCH_LIST_OMITTED: &str = "Omitted items";

/// `glob` 결과에 붙이는 경로 수 안내. 경로 수를 뒤에 붙임.
pub const SEARCH_GLOB_COUNT: &str = "Path count";

/// `glob` 결과에 붙이는 잘린 경로 수 안내. 경로 수를 뒤에 붙임.
pub const SEARCH_GLOB_OMITTED: &str = "Paths over the limit that were not shown";

/// `glob` 패턴 형식 오류 안내. 패턴을 뒤에 붙임.
pub const SEARCH_GLOB_BAD_PATTERN: &str = "Invalid glob pattern";

/// `glob` 일치 결과 없음 안내.
pub const SEARCH_GLOB_NO_MATCH: &str = "No path matches the pattern";

/// `grep` 결과에 붙이는 매치 줄 수 안내. 줄 수를 뒤에 붙임.
pub const SEARCH_GREP_COUNT: &str = "Matched line count";

/// `grep` 결과에 붙이는 상한 안내. 상한 3종과 긴 줄 처리를 밝힘.
pub const SEARCH_GREP_LIMIT_NOTE: &str =
    "Limits: matched lines and bytes per file. Long lines show match counts only";

/// `grep` 패턴 형식 오류 안내. 패턴을 뒤에 붙임.
pub const SEARCH_GREP_BAD_PATTERN: &str = "Search pattern is not a valid regex";

/// `grep` 일치 결과 없음 안내.
pub const SEARCH_GREP_NO_MATCH: &str = "No matching lines";
