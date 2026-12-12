//! 파일 읽기 상수. 읽기 페이지 상한과 기본 구간만 둠.

/// 읽기 한 번의 줄 상한. OpenCode 페이지 상한(2,000줄)을 채택.
pub const READ_MAX_LINES: usize = 2_000;

/// 읽기 한 번의 바이트 상한. OpenCode 페이지 상한(50KiB)을 채택.
pub const READ_MAX_BYTES: usize = 50 * 1024;

/// `limit`을 생략했을 때 쓰는 기본 줄 수. 페이지 상한과 같음.
pub const READ_DEFAULT_LIMIT: usize = READ_MAX_LINES;
