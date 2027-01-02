//! 심볼 도구 상수. 언어 확장자·파서 이름·결과 상한 값만 둠.

/// `file_diagnostics` 결과 글자 상한. 넘으면 앞부분만 넘김.
pub const SYMBOL_MAX_OUTPUT_CHARS: usize = 8 * 1024;

/// `file_symbols`·`file_diagnostics` 결과 항목 수 상한.
pub const SYMBOL_MAX_ITEMS: usize = 200;

/// `file_diagnostics` 기본 최소 심각도. 기본값 1이라 네 단계(1=오류, 2=경고, 3=정보, 4=힌트)를 모두 표시함.
/// 이 값을 올리면 숫자가 더 큰 약한 신호부터 잘림.
pub const SYMBOL_DEFAULT_MIN_SEVERITY: u8 = 1;

/// `file_diagnostics` 기본 표시 항목 수.
pub const SYMBOL_DEFAULT_MAX_ITEMS: usize = 100;

/// `file_diagnostics` 진단 대기 시간 상한 초. 넘으면 대기를 거부로 처리.
pub const SYMBOL_DIAGNOSTICS_TIMEOUT_SECONDS: u64 = 30;

/// 편집 직후 자동 LSP 진단 대기 시간 상한(초). 초과 시 오류 없이 건너뜀.
pub const AUTO_DIAGNOSTICS_TIMEOUT_SECONDS: u64 = 3;

/// `find_refs` 그립 폴백이 쓰는 파일당 매치 줄 상한.
pub const SYMBOL_FALLBACK_MAX_MATCHES: u64 = 50;

/// 그립 폴백이 쓰는 정규식 패턴을 심볼 이름으로 만드는 접미 문자.
pub const SYMBOL_REGEX_SUFFIX: &str = "\\b";

/// 파일 확장자와 언어 이름 짝. 확장자는 점 없는 소문자 그대로.
pub const LANGUAGE_FILE_EXTENSIONS: [(&str, &str); 17] = [
    ("php", "php"),
    ("php4", "php"),
    ("php5", "php"),
    ("cs", "csharp"),
    ("swift", "swift"),
    ("c", "c"),
    ("h", "c"),
    ("rs", "rust"),
    ("lua", "lua"),
    ("py", "python"),
    ("js", "javascript"),
    ("jsx", "javascript"),
    ("mjs", "javascript"),
    ("cjs", "javascript"),
    ("ts", "typescript"),
    ("tsx", "tsx"),
    ("rb", "ruby"),
];

/// 위 표에 없는 확장자 짝. 언어당 확장자가 여럿인 경우만.
pub const LANGUAGE_FILE_EXTENSIONS_EXTRA: [(&str, &str); 4] = [
    ("go", "go"),
    ("java", "java"),
    ("cpp", "cpp"),
    ("cc", "cpp"),
];
