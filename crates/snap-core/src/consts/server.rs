//! 서버 설정 상수. 수신 주소·포트·외부 바인딩 켜기 기본값과 로컬 루프백 주소 목록.

/// 서버 수신 기본 주소. 로컬 루프백(결정 2).
pub const DEFAULT_SERVER_BIND_ADDRESS: &str = "127.0.0.1";

/// 서버 기본 포트.
pub const DEFAULT_SERVER_PORT: u16 = 8737;

/// 서버 기본 외부 바인딩 여부. 기본은 꺼짐.
pub const DEFAULT_SERVER_ALLOW_EXTERNAL: bool = false;

/// 서버 기본 토큰 회전 여부. 기본은 고정 토큰(결정 75).
pub const DEFAULT_SERVER_ROTATE_TOKEN: bool = false;

/// 로컬 루프백 주소 목록. 이 목록 안 주소는 루프백 인증 정책을 따름(결정 76).
pub const LOOPBACK_ADDRESSES: [std::net::IpAddr; 2] = [
    std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
    std::net::IpAddr::V6(std::net::Ipv6Addr::LOCALHOST),
];

/// 세션 라우트 거부 상태: 토큰 인증 거부.
pub const SESSION_AUTH_STATUS: u16 = 401;

/// 세션 라우트 거부 상태: 접근 범위 밖 세션(결정 69 계승).
pub const SESSION_SCOPE_STATUS: u16 = 403;

/// 세션 라우트 거부 상태: 지정한 ID가 세션 목록에 없음.
pub const SESSION_NOT_FOUND_STATUS: u16 = 404;

/// 세션 라우트 거부 상태: 세션 파일을 읽지 못함.
pub const SESSION_READ_FAILED_STATUS: u16 = 500;

/// 세션 라우트 거부 상태: 요청 본문을 해석하지 못함.
pub const SESSION_BODY_FAILED_STATUS: u16 = 400;

/// 스트리밍 표시 SSE 이벤트 이름: 델타 조각.
pub const STREAM_EVENT_DELTA: &str = "delta";

/// 스트리밍 표시 SSE 이벤트 이름: 종료.
pub const STREAM_EVENT_END: &str = "end";

/// 스트리밍 표시 SSE 이벤트 이름: 오류.
pub const STREAM_EVENT_ERROR: &str = "error";

/// 스트리밍 표시 재연결 기본 대기 시간(밀리초). 클라이언트 재시도 간격 안내.
pub const STREAM_RETRY_MS: u64 = 3000;

/// 승인 요청 라우트 거부 상태: 지정한 ID가 대기 목록에 없음.
pub const APPROVAL_NOT_FOUND_STATUS: u16 = 404;

/// 승인 결정 라우트 거부 상태: 이미 결정이 확정된 요청.
pub const APPROVAL_DECIDED_STATUS: u16 = 409;

/// 승인 요청 라우트 거부 상태: 요청 본문을 해석하지 못했거나 결정 값이 잘못됨.
pub const APPROVAL_BODY_FAILED_STATUS: u16 = 400;

/// 승인 대기 통보 이벤트 이름: 대기 중 승인 요청.
pub const STREAM_EVENT_APPROVAL: &str = "approval";

/// 승인 대기 통보 이벤트 이름: 승인 결정 결과.
pub const STREAM_EVENT_DECISION: &str = "decision";

/// 승인 대기 통보 상태: 대기 중(결정 전).
pub const APPROVAL_STATE_PENDING: &str = "pending";

/// 승인 대기 통보 상태: 결정이 확정됨.
pub const APPROVAL_STATE_DECIDED: &str = "decided";

/// 결정 값: 승인.
pub const APPROVAL_DECISION_ALLOW: &str = "allow";

/// 결정 값: 거부.
pub const APPROVAL_DECISION_DENY: &str = "deny";

/// 지목 라우트 경로. 세션 ID는 경로 인자.
pub const SESSION_ROUTE_PATH: &str = "/session/{session_id}";

/// 이어 가기 라우트 경로.
pub const CONTINUE_ROUTE_PATH: &str = "/session/{session_id}/continue";

/// 표시 스트림 라우트 경로.
pub const STREAM_ROUTE_PATH: &str = "/session/{session_id}/stream";

/// 승인 대기 목록 라우트 경로.
pub const WAITING_ROUTE_PATH: &str = "/approval/waiting";

/// 승인 결정 라우트 경로. 열쇠는 경로 인자.
pub const DECISION_ROUTE_PATH: &str = "/approval/{key}/decision";

/// 스트림 응답 콘텐츠 타입.
pub const SSE_CONTENT_TYPE: &str = "text/event-stream";

/// 재연결 대기 시간 헤더 이름.
pub const RETRY_HEADER: &str = "retry";

/// 로컬 CA 파일 이름. 설정 폴더 안 `tls/` 아래.
pub const TLS_CA_CERT_FILE: &str = "ca-cert.pem";

/// 로컬 CA 개인키 파일 이름. 지금은 쓰기만 하고 권한 좁히기는 하지 않음(`tls.rs` 정본).
pub const TLS_CA_KEY_FILE: &str = "ca-key.pem";

/// 서버 인증서 개인키 파일 이름.
pub const TLS_SERVER_KEY_FILE: &str = "server-key.pem";

/// 서버 인증서 파일 이름.
pub const TLS_SERVER_CERT_FILE: &str = "server-cert.pem";

/// 접속 기기에서 한 번 설치하는 로컬 CA 신뢰 안내 파일 이름.
pub const TLS_TRUST_README_FILE: &str = "trust-readme.md";

/// 로컬 CA 기본 유효 기간(일). 10년.
pub const TLS_CA_DAYS_VALID: i64 = 3650;

/// 서버 인증서 기본 유효 기간(일). 825일(브라우저 관행 상한).
pub const TLS_SERVER_DAYS_VALID: i64 = 825;

/// 로컬 CA 기본 조직 이름.
pub const TLS_CA_ORG: &str = "snap local CA";

/// 서버 인증서 기본 이름.
pub const TLS_SERVER_CN: &str = "snap local server";
