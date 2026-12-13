//! 서버 인증 상수. 토큰 자격 칸 이름과 환경 변수 이름.

/// 자격 파일 안 서버 토큰 칸 이름. `api_keys` 객체와 섞지 않음.
pub const AUTH_TOKEN_KEY: &str = "server_token";

/// 서버 토큰을 주입하는 환경 변수 이름. 결정 70 `SNAP_` 접두 관례를 따름.
pub const AUTH_TOKEN_ENV_KEY: &str = "SNAP_SERVER_TOKEN";
