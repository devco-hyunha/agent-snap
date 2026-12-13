//! 2층 토글 상수. 파일 기본값과 층 이름 키만 둔다.

/// 파일 층 기본값. 파일에 설정이 없으면 색인은 켠다(세션 층이 강제할 수 있음).
pub const TOGGLE_FILE_DEFAULT: bool = true;

/// 토글 출처 층 이름 키. 파일(설정) 층.
pub const TOGGLE_SOURCE_FILE: &str = "file";

/// 토글 출처 층 이름 키. 세션(강제) 층.
pub const TOGGLE_SOURCE_SESSION: &str = "session";
