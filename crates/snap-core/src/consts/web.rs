//! 웹 도구 상수. 시간 값과 도구 이름만 둠.

/// 웹 읽기 헤더 대기 기본 초. 요청 전체 시간 한도.
pub const WEB_HEADER_WAIT_SECONDS: f64 = 120.0;

/// 웹 읽기 본문 조각 유휴 기본 초. 조각 사이 최대 대기.
pub const WEB_STREAM_IDLE_SECONDS: f64 = 120.0;

/// 웹 읽기 도구 이름. 등록 목록 조회 키.
pub const WEB_FETCH_TOOL_NAME: &str = "web_fetch";

/// 웹 쓰기 도구 이름. 등록 목록 조회 키.
pub const WEB_WRITE_TOOL_NAME: &str = "web_write";

/// 웹 쓰기 업로드 시간 상한 초. 읽기 헤더 대기와 같은 값을 씀.
pub const WEB_UPLOAD_TIMEOUT_SECONDS: f64 = WEB_HEADER_WAIT_SECONDS;

/// 웹 읽기 리다이렉트 추적 상한. 순환 리다이렉트를 막음.
pub const WEB_MAX_REDIRECTS: usize = 10;
