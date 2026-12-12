//! 목록·검색 상수. 고정 제외 이름과 목록·검색 상한 값만 둠.

/// 목록·검색에서 항상 빼는 폴더 이름. `.git`·`target`.
pub const EXCLUDED_DIRS: [&str; 2] = [".git", "target"];

/// 목록·검색 결과가 모델에 넘어가는 글자 상한. 이 넘침까지 앞부분만 넘김.
pub const SEARCH_MAX_OUTPUT_CHARS: usize = 8 * 1024;

/// `list_dir` 결과 항목 수 상한. 넘치면 항목을 세어 안내에 붙임.
pub const LIST_MAX_ENTRIES: usize = 1_000;

/// `glob` 결과 경로 수 상한. 넘치면 잘린 수를 세어 안내에 붙임.
pub const GLOB_MAX_PATHS: usize = 500;

/// `grep` 파일당 매치 줄 수 기본값. ripgrep `-m`에 대응.
pub const GREP_DEFAULT_MAX_MATCHES: u64 = 200;

/// `grep` 출력 줄 길이 기본값. ripgrep `-M`에 대응.
pub const GREP_DEFAULT_MAX_COLUMNS: u64 = 1_000;

/// `grep` 파일당 읽는 바이트 기본값. 50KiB.
pub const GREP_DEFAULT_MAX_BYTES: u64 = 50 * 1024;
