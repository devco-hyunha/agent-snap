//! 영어 심볼 도구 문구. 심볼 탐색·교체·진단이 모델에 넘기는 사람 문구만 둠.

/// `find_symbol` 설명. 안전 순서 권고를 포함.
pub const SYMBOL_DESCRIPTION_FIND: &str =
    "Find symbol locations by name. Check find_refs before replacing";

/// `file_symbols` 설명.
pub const SYMBOL_DESCRIPTION_OVERVIEW: &str =
    "List symbols in a file with names, kinds, and line positions";

/// `find_refs` 설명. 폴백 표시 규칙을 밝힘.
pub const SYMBOL_DESCRIPTION_REFS: &str =
    "List references to a symbol. Falls back to text search and marks the result";

/// `find_declaration` 설명.
pub const SYMBOL_DESCRIPTION_DECLARATION: &str =
    "Find where a symbol is declared. Falls back to text search on parse failure";

/// `replace_symbol` 설명. 안전 순서 권고를 포함.
pub const SYMBOL_DESCRIPTION_REPLACE: &str =
    "Replace code for one symbol. Check find_refs before replacing";

/// `rename_symbol` 설명. 안전 순서 권고를 포함.
pub const SYMBOL_DESCRIPTION_RENAME: &str = "Rename a symbol. Check find_refs before renaming";

/// `file_diagnostics` 설명.
pub const SYMBOL_DESCRIPTION_DIAGNOSTICS: &str =
    "List file diagnostics. Starts only the needed language server and groups by symbol";

/// 심볼 이름 인자 설명.
pub const SYMBOL_SCHEMA_SYMBOL: &str = "Symbol name to look up";

/// 파일 경로 인자 설명.
pub const SYMBOL_SCHEMA_PATH: &str = "File path inside the working folder";

/// 새 이름 인자 설명.
pub const SYMBOL_SCHEMA_NEW_NAME: &str = "New symbol name";

/// 새 코드 본문 인자 설명.
pub const SYMBOL_SCHEMA_REPLACEMENT: &str = "New code body for the replacement";

/// 최소 심각도 인자 설명.
pub const SYMBOL_SCHEMA_MIN_SEVERITY: &str = "Minimum severity to show. 1=error, 2=warning, 3=info, 4=hint, so smaller means stronger. Default 1 shows every level, and raising it drops the weaker levels first";

/// 표시 항목 수 상한 인자 설명.
pub const SYMBOL_SCHEMA_MAX_ITEMS: &str = "Maximum number of items to show";

/// 심볼 종류 인자 설명.
pub const SYMBOL_SCHEMA_KIND: &str =
    "Symbol kind name (for example function, class). Empty for all";

/// 심볼 종류 없이 이름만 맞는 심볼을 찾지 못한 안내.
pub const SYMBOL_NOT_FOUND: &str = "No symbol matches the name";

/// 해당 언어 파서가 없어 텍스트 검색으로 폴백한 안내.
pub const SYMBOL_FALLBACK_TEXT: &str = "text search result";

/// 파싱 실패로 텍스트 검색으로 폴백한 안내.
pub const SYMBOL_FALLBACK_PARSE: &str = "Tree parsing failed. Replaced with text search";

/// 결과에 붙이는 심볼 수 안내. 수를 뒤에 붙임.
pub const SYMBOL_COUNT: &str = "Symbol count";

/// 결과에 붙이는 잘린 항목 수 안내. 수를 뒤에 붙임.
pub const SYMBOL_OMITTED: &str = "Items over the limit that were not shown";

/// 결과에 붙이는 진단 수 안내. 수를 뒤에 붙임.
pub const SYMBOL_DIAGNOSTICS_COUNT: &str = "Diagnostic count";

/// 결과에 붙이는 심각도 필터 안내.
pub const SYMBOL_DIAGNOSTICS_FILTER: &str = "Shown at or above the severity filter";

/// 진단 대기가 시간 상한을 넘은 거부 안내.
pub const SYMBOL_DIAGNOSTICS_TIMEOUT: &str = "Waiting for diagnostics passed the time limit";

/// 언어 서버가 없어 진단할 수 없다는 거부 안내.
pub const SYMBOL_DIAGNOSTICS_NO_SERVER: &str = "No diagnostics server found for this language";

/// 진단 서버 실행 실패 거부 안내.
pub const SYMBOL_DIAGNOSTICS_START_FAILED: &str = "Could not start the diagnostics server";

/// 심볼 이름에 텍스트 검색이 못 쓰는 문자가 있어 폴백을 못 한 안내.
pub const SYMBOL_FALLBACK_PATTERN_FAILED: &str =
    "The name has regex metacharacters, so the text search fallback cannot run";

/// 교체·이름 바꾸기 성공 문구. 파일 표시 뒤에 붙임.
pub const SYMBOL_EDIT_DONE: &str = "Changed by symbol";

/// 교체 실패 안내. 심볼 위치를 못 잡았음을 밝힘.
pub const SYMBOL_REPLACE_NOT_FOUND: &str =
    "Could not find the symbol to replace. Check references with find_refs first";

/// 이름 바꾸기 실패 안내. 새 이름이 기존 이름과 같음을 밝힘.
pub const SYMBOL_RENAME_SAME: &str = "The new name is the same as the old name";
