//! 설정 기본값.
/// snap 설정 폴더 이름.
pub const CONFIG_DIR_NAME: &str = "snap";

/// 설정 폴더 위치를 정하는 환경 변수 이름. 결정 70.
pub const CONFIG_DIR_ENV_KEY: &str = "SNAP_CONFIG_DIR";

/// 유닉스 설정 기본 폴더 환경 변수 이름.
pub const XDG_CONFIG_HOME_ENV_KEY: &str = "XDG_CONFIG_HOME";

/// 홈 경로 환경 변수 이름.
pub const HOME_ENV_KEY: &str = "HOME";

/// 유닉스 설정 기본 폴더 이름. `XDG_CONFIG_HOME`이 비어 있으면 씀.
pub const UNIX_CONFIG_HOME_DIR: &str = ".config";

/// Windows 설정 기본 경로 환경 변수 이름.
pub const APPDATA_ENV_KEY: &str = "APPDATA";

/// Windows 사용자 홈 경로 환경 변수 이름. `APPDATA`가 비어 있으면 씀.
pub const USERPROFILE_ENV_KEY: &str = "USERPROFILE";

/// 자격 파일 이름.
pub const CREDENTIALS_FILE_NAME: &str = "credentials.jsonc";

/// 자격 파일 최상위 키 이름.
pub const API_KEYS_KEY: &str = "api_keys";

/// 언어 기본값.
pub const DEFAULT_LANGUAGE: &str = "ko";

/// 한국어 언어 값.
pub const LANGUAGE_KO: &str = "ko";

/// 영어 언어 값.
pub const LANGUAGE_EN: &str = "en";

/// 언어 허용값 목록.
pub const ALLOWED_LANGUAGES: [&str; 2] = [LANGUAGE_KO, LANGUAGE_EN];

/// snap 설정 파일 이름.
pub const SNAP_FILE_NAME: &str = "snap.jsonc";

/// 재시도 횟수 기본값.
pub const DEFAULT_RETRIES: u64 = 3;

/// 재시도 대기 최소 초 기본값.
pub const DEFAULT_BACKOFF_MIN_SECONDS: f64 = 1.0;

/// 재시도 대기 최대 초 기본값.
pub const DEFAULT_BACKOFF_MAX_SECONDS: f64 = 30.0;

/// 재시도 권유 최대 초 기본값.
pub const DEFAULT_RETRY_AFTER_MAX_SECONDS: f64 = 60.0;

/// 연결 시도 최대 초 기본값.
pub const DEFAULT_CONNECT_SECONDS: f64 = 10.0;

/// 응답 헤더 대기 최대 초 기본값.
pub const DEFAULT_HEADER_WAIT_SECONDS: f64 = 300.0;

/// 응답 스트림 대기 최대 초 기본값.
pub const DEFAULT_STREAM_IDLE_SECONDS: f64 = 120.0;

/// 헬스 대기 최대 초 기본값. 루프 시작 전 `/health` 200 대기.
pub const DEFAULT_HEALTH_WAIT_SECONDS: f64 = 120.0;

/// 헬스 폴링 간격 초 기본값.
pub const DEFAULT_HEALTH_POLL_SECONDS: f64 = 2.0;

/// 헬스 대기 경로. 엔드포인트 주소에 이어 붙임.
pub const HEALTH_PATH: &str = "health";

/// 준비 중 상태 코드. 서버가 응답은 하지만 모델이 아직 안 준비됨(로딩 중 503 포함).
pub const HEALTH_BUSY_STATUS: u16 = 503;

/// 헬스 없음 상태 코드. 헬스 경로가 없는 서버는 이 코드로 답함(스트라 등).
pub const HEALTH_MISSING_STATUS: u16 = 404;

/// Ollama 자동 발견 기본 주소.
pub const DEFAULT_OLLAMA_BASE_URL: &str = "http://127.0.0.1:11434/v1";

/// LM Studio 자동 발견 기본 주소.
pub const DEFAULT_LMSTUDIO_BASE_URL: &str = "http://127.0.0.1:1234/v1";

/// 모델 맥락 토큰 한도 기본값.
pub const DEFAULT_CONTEXT_WINDOW: u64 = 65536;

/// 도구 호출 형식 기본값. `openai`.
pub const DEFAULT_TOOL_CALL_FORM: crate::agent::format::ToolCallFormat =
    crate::agent::format::ToolCallFormat::Openai;
