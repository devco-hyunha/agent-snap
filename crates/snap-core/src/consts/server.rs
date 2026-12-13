//! 서버 설정 상수. 수신 주소·포트·외부 바인딩 켜기 기본값과 로컬 루프백 주소 목록.

/// 서버 수신 기본 주소. 로컬 루프백(결정 2).
pub const DEFAULT_SERVER_BIND_ADDRESS: &str = "127.0.0.1";

/// 서버 기본 포트.
pub const DEFAULT_SERVER_PORT: u16 = 8737;

/// 서버 기본 외부 바인딩 여부. 기본은 꺼짐.
pub const DEFAULT_SERVER_ALLOW_EXTERNAL: bool = false;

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
