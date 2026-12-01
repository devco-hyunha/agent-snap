//! 목록·검색 도구 문구. 목록·패널 검색이 모델에 넘기는 사람 문구만 둠.

/// `list_dir`·`glob`·`grep` 스키마의 `path` 설명.
pub const SEARCH_SCHEMA_PATH: &str = "시작 폴더 경로(비우면 작업 폴더)";

/// `glob`·`grep` 스키마의 `pattern` 설명.
pub const SEARCH_SCHEMA_PATTERN: &str = "검색 패턴(glob은 *·** 문자열, grep은 정규식)";

/// `grep` 스키마의 `max_matches` 설명.
pub const SEARCH_SCHEMA_MAX_MATCHES: &str = "파일당 매치 줄 상한";

/// `grep` 스키마의 `max_columns` 설명.
pub const SEARCH_SCHEMA_MAX_COLUMNS: &str = "출력 줄 길이 상한(긴 줄은 매치 수만 표시)";

/// `grep` 스키마의 `max_bytes` 설명.
pub const SEARCH_SCHEMA_MAX_BYTES: &str = "파일당 읽는 바이트 상한";

/// `list_dir` 결과에 붙이는 고정 제외 안내.
pub const SEARCH_EXCLUDED_NOTE: &str = "고정 제외: .git, target (숨김 항목은 표시하지 않음)";

/// `list_dir` 결과에 붙이는 항목 수 안내. 항목 수를 뒤에 붙임.
pub const SEARCH_LIST_COUNT: &str = "항목 수";

/// `list_dir` 결과에 붙이는 잘린 항목 수 안내. 항목 수를 뒤에 붙임.
pub const SEARCH_LIST_OMITTED: &str = "표시하지 않은 항목 수";

/// `glob` 결과에 붙이는 경로 수 안내. 경로 수를 뒤에 붙임.
pub const SEARCH_GLOB_COUNT: &str = "경로 수";

/// `glob` 결과에 붙이는 잘린 경로 수 안내. 경로 수를 뒤에 붙임.
pub const SEARCH_GLOB_OMITTED: &str = "상한을 넘어 표시하지 않은 경로 수";

/// `glob` 패턴 형식 오류 안내. 패턴을 뒤에 붙임.
pub const SEARCH_GLOB_BAD_PATTERN: &str = "glob 패턴이 올바르지 않습니다";

/// `glob` 일치 결과 없음 안내.
pub const SEARCH_GLOB_NO_MATCH: &str = "패턴과 일치하는 경로가 없습니다";

/// `grep` 결과에 붙이는 매치 줄 수 안내. 줄 수를 뒤에 붙임.
pub const SEARCH_GREP_COUNT: &str = "매치 줄 수";

/// `grep` 결과에 붙이는 상한 안내. 상한 3종과 긴 줄 처리를 밝힘.
pub const SEARCH_GREP_LIMIT_NOTE: &str = "상한: 파일당 매치 줄·읽는 바이트. 긴 줄은 매치 수만 표시";

/// `grep` 패턴 형식 오류 안내. 패턴을 뒤에 붙임.
pub const SEARCH_GREP_BAD_PATTERN: &str = "검색 패턴이 정규식으로 올바르지 않습니다";

/// `grep` 일치 결과 없음 안내.
pub const SEARCH_GREP_NO_MATCH: &str = "일치하는 줄이 없습니다";
