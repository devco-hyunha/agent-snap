//! 서버 설정 상수. 수신 주소·포트·외부 바인딩 켜기 기본값과 로컬 루프백 주소 목록.

/// 서버 수신 기본 주소. 로컬 루프백.
pub const DEFAULT_SERVER_BIND_ADDRESS: &str = "127.0.0.1";

/// 서버 기본 포트.
pub const DEFAULT_SERVER_PORT: u16 = 55344;

/// 서버 기본 외부 바인딩 여부. 기본은 꺼짐.
pub const DEFAULT_SERVER_ALLOW_EXTERNAL: bool = false;

/// 서버 기본 토큰 회전 여부. 기본은 고정 토큰.
pub const DEFAULT_SERVER_ROTATE_TOKEN: bool = false;

/// 로컬 루프백 주소 목록. 이 목록 안 주소는 루프백 인증 정책을 따름.
pub const LOOPBACK_ADDRESSES: [std::net::IpAddr; 2] = [
    std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
    std::net::IpAddr::V6(std::net::Ipv6Addr::LOCALHOST),
];

/// 세션 라우트 거부 상태: 토큰 인증 거부.
pub const SESSION_AUTH_STATUS: u16 = 401;

/// 세션 라우트 거부 상태: 접근 범위 밖 세션.
pub const SESSION_SCOPE_STATUS: u16 = 403;

/// 세션 라우트 거부 상태: 지정한 ID가 세션 목록에 없음.
pub const SESSION_NOT_FOUND_STATUS: u16 = 404;

/// 세션 라우트 거부 상태: 세션 파일을 읽지 못함.
pub const SESSION_READ_FAILED_STATUS: u16 = 500;

/// 세션 라우트 거부 상태: 요청 본문을 해석하지 못함.
pub const SESSION_BODY_FAILED_STATUS: u16 = 400;

/// 스트리밍 표시 SSE 이벤트 이름: 델타 조각.
pub const STREAM_EVENT_DELTA: &str = "delta";

/// 실시간 세션 스트림 경로. 세션 ID는 경로 인자.
pub const LIVE_STREAM_ROUTE_PATH: &str = "/sessions/{session_id}/stream";

/// 실시간 세션 스트림 이벤트 이름: 사용자 메시지.
pub const LIVE_EVENT_USER_MESSAGE: &str = "user_message";

/// 실시간 세션 스트림 이벤트 이름: 어시스턴트 생각(추론) 델타.
pub const LIVE_EVENT_REASONING_TEXT: &str = "reasoning_text";

/// 실시간 세션 스트림 이벤트 이름: 어시스턴트 델타.
pub const LIVE_EVENT_ASSISTANT_TEXT: &str = "assistant_text";

/// 실시간 세션 스트림 이벤트 이름: 도구 호출.
pub const LIVE_EVENT_TOOL_CALL: &str = "tool_call";

/// 실시간 세션 스트림 이벤트 이름: 도구 결과.
pub const LIVE_EVENT_TOOL_RESULT: &str = "tool_result";

/// 실시간 세션 스트림 이벤트 이름: 승인 요청.
pub const LIVE_EVENT_APPROVAL_REQUEST: &str = "approval_request";

/// 실시간 세션 스트림 이벤트 이름: 승인 결정.
pub const LIVE_EVENT_APPROVAL_DECISION: &str = "decision";

/// 실시간 세션 스트림 이벤트 이름: 세션 종료.
pub const LIVE_EVENT_SESSION_END: &str = "session_end";

/// 실시간 세션 스트림 이벤트 이름: interrupt로 실행이 멈춤. 세션 종료가 아님.
pub const LIVE_EVENT_TURN_INTERRUPTED: &str = "turn_interrupted";

/// 실시간 세션 스트림 이벤트의 세션 커서 필드 이름.
pub const LIVE_EVENT_AFTER_FIELD: &str = "after";

/// 실시간 세션 스트림 이벤트의 세션 식별 필드 이름.
pub const LIVE_EVENT_SESSION_FIELD: &str = "session_id";

/// 실시간 세션 스트림 재연결 기준 시작 번호.
pub const LIVE_STREAM_FIRST_AFTER: u64 = 1;

/// 실시간 세션 스트림 세션별 이벤트 보관 한도. 이 수를 넘기면 가장 오래된 것부터 버림.
pub const LIVE_STREAM_LIST_CAPACITY: usize = 256;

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

/// 결정 값: 한 번 승인.
pub const APPROVAL_DECISION_ALLOW: &str = "allow";

/// 결정 값: 이번 세션 동안 승인.
pub const APPROVAL_DECISION_ALLOW_SESSION: &str = "allow_session";

/// 결정 값: 패턴 규칙 영속 저장 후 승인.
pub const APPROVAL_DECISION_ALLOW_PATTERN: &str = "allow_pattern";

/// 결정 값: 거부.
pub const APPROVAL_DECISION_DENY: &str = "deny";

/// 세션 목록 조회 라우트 경로.
pub const SESSION_LIST_ROUTE_PATH: &str = "/sessions";

/// 새 세션 생성 라우트 경로.
pub const SESSION_CREATE_ROUTE_PATH: &str = "/sessions";

/// 지목 라우트 경로. 세션 ID는 경로 인자.
pub const SESSION_ROUTE_PATH: &str = "/session/{session_id}";

/// 턴 실행 라우트 경로.
pub const TURN_ROUTE_PATH: &str = "/sessions/{session_id}/turn";

/// 비동기 턴 실행 라우트 경로. 즉시 202 수락 후 백그라운드 실행.
pub const TURN_ASYNC_ROUTE_PATH: &str = "/sessions/{session_id}/turn_async";

/// 비동기 턴 수락 상태 코드.
pub const TURN_ACCEPTED_STATUS: u16 = 202;

/// 이어 가기 라우트 경로.
pub const CONTINUE_ROUTE_PATH: &str = "/session/{session_id}/continue";

/// 표시 스트림 라우트 경로.
pub const STREAM_ROUTE_PATH: &str = "/session/{session_id}/stream";

/// 승인 대기 목록 라우트 경로.
pub const WAITING_ROUTE_PATH: &str = "/approval/waiting";

/// 승인 결정 라우트 경로. 열쇠는 경로 인자.
pub const DECISION_ROUTE_PATH: &str = "/approval/{key}/decision";

/// 세션 승인 회신 라우트 경로. 도구 확인 요청에 승인·거부를 회신함.
pub const SESSION_APPROVAL_ROUTE_PATH: &str = "/sessions/{session_id}/approval";

/// 세션 실행 멈춤 라우트 경로. 실행을 멈추고 멈춘 지점을 저장함(세션 종료 아님).
pub const SESSION_INTERRUPT_ROUTE_PATH: &str = "/sessions/{session_id}/interrupt";

/// 세션 이름 변경 라우트 경로. 메타데이터 파일에 이름을 씀.
pub const SESSION_RENAME_ROUTE_PATH: &str = "/sessions/{session_id}";

/// 세션 아카이브 라우트 경로. 세션 파일을 아카이브 폴더로 옮김.
pub const SESSION_ARCHIVE_ROUTE_PATH: &str = "/sessions/{session_id}";

/// 사이드 채팅 라우트 경로. 같은 세션 안에서 독립 대화 스레드를 여는 창구.
pub const SIDE_CHAT_ROUTE_PATH: &str = "/sessions/{session_id}/side";

/// 사이드 채팅 라우트 거부 상태: 사이드 메시지 모델 실행 실패.
pub const SIDE_MODEL_FAILED_STATUS: u16 = 500;

/// 설정 읽기 라우트 경로. 적용된 큐 깊이를 싣음.
pub const SETTINGS_READ_ROUTE_PATH: &str = "/settings";

/// 설정 쓰기 라우트 경로. 큐 깊이를 받아 설정 파일에 씀.
pub const SETTINGS_WRITE_ROUTE_PATH: &str = "/settings";

/// 모델 목록 조회 라우트 경로. 키·주소 없이 이름·ID·창 크기만 반환.
pub const MODELS_LIST_ROUTE_PATH: &str = "/models";

/// 체크포인트 복원 라우트 경로. `restore_code`·`restore_conversation` 조합으로 코드·대화 선택 복원.
pub const CHECKPOINT_RESTORE_ROUTE_PATH: &str = "/sessions/{session_id}/checkpoint/restore";

/// 워크스페이스 조회·전환 라우트 경로. 현재 바인딩된 작업 폴더 요약을 반환.
pub const WORKSPACE_ROUTE_PATH: &str = "/workspace";

/// 워크스페이스 허용 목록 등록 라우트 경로. 존재하는 폴더를 동적 허용 목록에 추가.
pub const WORKSPACE_REGISTER_ROUTE_PATH: &str = "/workspace/register";

/// 승인 대기 목록 라우트 경로. 전 세션의 대기 중 승인 요청을 싣음.
pub const APPROVALS_LIST_ROUTE_PATH: &str = "/approvals";

/// 중간 지시 라우트 경로. 실행 중 보낸 지시를 큐에 쌓음.
pub const SESSION_QUEUE_ROUTE_PATH: &str = "/sessions/{session_id}/message";

/// 터미널 WebSocket 라우트 경로. 접속마다 PTY 하나를 만들고 연결이 끝나면 함께 정리함.
pub const TERMINAL_WS_ROUTE_PATH: &str = "/terminals";

/// 터미널 WebSocket 인증 토큰 쿼리 이름. 브라우저는 WebSocket에 헤더를 못 보내 쿼리로 받음.
pub const TERMINAL_TOKEN_QUERY: &str = "token";

/// 큐 지시 수정·취소 라우트 경로. 인덱스는 경로 인자.
pub const SESSION_QUEUE_ITEM_ROUTE_PATH: &str = "/sessions/{session_id}/queue/{index}";

/// 파일 조회 라우트 경로. 프로젝트 폴더 아래 상대 경로를 쿼리로 받음.
pub const FILES_ROUTE_PATH: &str = "/files";

/// 변경사항 diff 조회 라우트 경로. 프로젝트의 git 워킹 트리 변경을 받음.
pub const DIFF_ROUTE_PATH: &str = "/diff";

/// 인라인 코멘트 등록 라우트 경로. diff 특정 라인에 리뷰 코멘트를 저장.
pub const COMMENTS_ROUTE_PATH: &str = "/comments";

/// diff hunk 위아래 문맥 줄 수. unified diff 관행 기본값과 같다.
pub const DIFF_CONTEXT_LINES: usize = 3;

/// diff 라우트 거부 상태: 토큰 인증 거부.
pub const DIFF_AUTH_STATUS: u16 = 401;

/// 코멘트 라우트 거부 상태: 요청 본문을 해석하지 못했거나 필수 값이 비었음.
pub const COMMENTS_BODY_FAILED_STATUS: u16 = 400;

/// 파일 라우트 거부 상태: 토큰 인증 거부.
pub const FILES_AUTH_STATUS: u16 = 401;

/// 파일 라우트 거부 상태: 요청 경로가 프로젝트 폴더 밖으로 이탈.
pub const FILES_OUT_OF_SCOPE_STATUS: u16 = 403;

/// 파일 라우트 거부 상태: 지정한 경로가 없음.
pub const FILES_NOT_FOUND_STATUS: u16 = 404;

/// 파일 라우트 거부 상태: 파일 내용을 읽지 못함.
pub const FILES_READ_FAILED_STATUS: u16 = 500;

/// 파일 내용 표시 상한(바이트). 초과분은 잘라내고 그 사실을 클라이언트에 알림.
pub const FILES_CONTENT_LIMIT_BYTES: usize = 512 * 1024;

/// interrupt 라우트 거부 상태: 멈춘 지점을 저장하지 못함.
pub const INTERRUPT_STORE_FAILED_STATUS: u16 = 500;

/// 지시 라우트 거부 상태: 큐가 가득 차서 새 지시를 쌓지 못함.
pub const QUEUE_FULL_STATUS: u16 = 503;

/// 실시간 세션 스트림 이벤트 이름: 중간 지시가 큐에 쌓임.
pub const LIVE_EVENT_MESSAGE_QUEUED: &str = "message_queued";

/// 실시간 세션 스트림 이벤트 이름: 중간 지시가 큐 한도로 거부됨.
pub const LIVE_EVENT_MESSAGE_REJECTED: &str = "message_rejected";

/// 실시간 세션 스트림 이벤트 이름: 감시가 감지 하나를 알림.
pub const LIVE_EVENT_MONITOR_DETECTED: &str = "monitor_detected";

/// 실시간 세션 스트림 이벤트 이름: 컨텍스트 압축 발생 알림.
pub const LIVE_EVENT_COMPACT_NOTICE: &str = "compact_notice";

/// 스트림 응답 콘텐츠 타입.
pub const SSE_CONTENT_TYPE: &str = "text/event-stream";

/// 재연결 대기 시간 헤더 이름.
pub const RETRY_HEADER: &str = "retry";

/// 재연결 복구 기준 커서를 담는 요청 헤더 이름. 값은 마지막에 받은 `after` 번호.
pub const LAST_EVENT_ID_HEADER: &str = "last-event-id";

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

/// CORS에서 정확 일치로 허용하는 Tauri 앱 출처 목록.
pub const CORS_ALLOWED_EXACT_ORIGINS: [&str; 3] = [
    "tauri://localhost",
    "http://tauri.localhost",
    "https://tauri.localhost",
];

/// CORS에서 http/https 및 선택적 포트와 함께 허용하는 루프백 호스트 목록.
pub const CORS_ALLOWED_LOOPBACK_HOSTS: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

/// CORS 프리플라이트에서 허용하는 HTTP 메서드 목록.
pub const CORS_ALLOWED_METHODS: &str = "GET, POST, PUT, PATCH, DELETE, OPTIONS";

/// CORS 프리플라이트에서 허용하는 요청 헤더 목록.
pub const CORS_ALLOWED_HEADERS: &str = "Authorization, Content-Type, Last-Event-ID";

/// 교차 출처 클라이언트에 노출하는 응답 헤더 목록.
pub const CORS_EXPOSED_HEADERS: &str = "retry";

/// CORS 프리플라이트 응답 캐시 유효 시간(초).
pub const CORS_PREFLIGHT_MAX_AGE: &str = "600";

/// 아카이브 세션 목록 조회 경로.
pub const SESSION_ARCHIVED_LIST_ROUTE_PATH: &str = "/sessions/archived";

/// 아카이브 세션 복원 경로.
pub const SESSION_RESTORE_ROUTE_PATH: &str = "/sessions/{id}/restore";

/// 세션 분기(복제) 경로.
pub const SESSION_FORK_ROUTE_PATH: &str = "/sessions/{id}/fork";

/// 체크포인트 타임라인 목록 조회 경로.
pub const CHECKPOINT_LIST_ROUTE_PATH: &str = "/sessions/{id}/checkpoints";

/// 변경사항 파일 단위 되돌리기 경로.
pub const DIFF_REVERT_ROUTE_PATH: &str = "/diff/revert";

/// 큐 즉시 전달(중단 후 실행) 경로.
pub const SESSION_QUEUE_FLUSH_ROUTE_PATH: &str = "/sessions/{id}/queue/flush";

/// 큐 즉시 전달 시 직전 턴 종료를 기다리는 폴링 간격(밀리초).
pub const QUEUE_FLUSH_WAIT_POLL_MS: u64 = 50;

/// 큐 즉시 전달 시 직전 턴 종료 최대 대기 횟수.
pub const QUEUE_FLUSH_WAIT_MAX_ATTEMPTS: usize = 100;

/// 세션 수동 압축 라우트 경로.
pub const SESSION_COMPACT_ROUTE_PATH: &str = "/sessions/{id}/compact";

/// 세션 누적 토큰·비용·예산 조회 라우트 경로.
pub const SESSION_USAGE_ROUTE_PATH: &str = "/sessions/{id}/usage";

/// 첨부 컨텍스트 파일 1건당 최대 읽기 바이트 수(32 KiB).
pub const CONTEXT_FILE_MAX_BYTES: usize = 32 * 1024;

/// 턴당 첨부 가능한 컨텍스트 파일 최대 개수.
pub const CONTEXT_FILES_MAX_COUNT: usize = 10;

/// 재귀 파일 목록 조회 시 반환할 최대 파일 수.
pub const FILES_RECURSIVE_MAX_ENTRIES: usize = 500;

/// 재귀 파일 목록 조회에서 건너뛸 폴더 이름 목록.
pub const FILES_RECURSIVE_SKIP_DIRS: [&str; 6] =
    [".git", "node_modules", "target", ".snap", ".local", "dist"];

/// `Host` 헤더 DNS 리바인딩 방어에서 허용하는 루프백 호스트 목록.
pub const HOST_ALLOWED_LOOPBACK: [&str; 3] = ["localhost", "127.0.0.1", "[::1]"];

/// 커스텀 슬래시 명령 목록 조회 라우트 경로.
pub const COMMANDS_LIST_ROUTE_PATH: &str = "/commands";

/// 커스텀 슬래시 명령 마크다운 파일 보관 폴더 이름.
pub const COMMANDS_DIR_NAME: &str = "commands";

/// 커스텀 슬래시 명령 파일 1건당 최대 읽기 바이트 수(32 KiB).
pub const COMMANDS_MAX_FILE_BYTES: usize = 32 * 1024;

/// 커스텀 슬래시 명령 최대 반환 개수.
pub const COMMANDS_MAX_COUNT: usize = 50;

/// 체크포인트 턴별 Diff 미리보기 라우트 경로.
pub const CHECKPOINT_DIFF_ROUTE_PATH: &str = "/sessions/{id}/checkpoints/{index}/diff";

/// 영속 승인 패턴 목록 조회 라우트 경로.
pub const APPROVAL_PATTERNS_ROUTE_PATH: &str = "/approval/patterns";

/// 영속 승인 패턴 단건 삭제 라우트 경로.
pub const APPROVAL_PATTERN_ITEM_ROUTE_PATH: &str = "/approval/patterns/{index}";

/// 파일 내용 저장 라우트 경로.
pub const FILES_WRITE_ROUTE_PATH: &str = "/files/write";

/// 파일·폴더 생성 라우트 경로.
pub const FILES_CREATE_ROUTE_PATH: &str = "/files/create";

/// 파일·폴더 이름 변경 라우트 경로.
pub const FILES_RENAME_ROUTE_PATH: &str = "/files/rename";

/// 워크스페이스 전역 텍스트 검색(grep) 라우트 경로.
pub const FILES_SEARCH_ROUTE_PATH: &str = "/files/search";

/// 전역 텍스트 검색 최대 반환 매치 수.
pub const FILES_SEARCH_MAX_MATCHES: usize = 200;

/// 변경사항 스테이징 라우트 경로.
pub const DIFF_STAGE_ROUTE_PATH: &str = "/diff/stage";

/// 변경사항 언스테이징 라우트 경로.
pub const DIFF_UNSTAGE_ROUTE_PATH: &str = "/diff/unstage";

/// 변경사항 Hunk 단위 되돌리기 라우트 경로.
pub const DIFF_REVERT_HUNK_ROUTE_PATH: &str = "/diff/revert-hunk";

/// 변경사항 로컬 커밋 라우트 경로.
pub const DIFF_COMMIT_ROUTE_PATH: &str = "/diff/commit";

/// 설정 엔드포인트·모델·키 마스킹 조회 라우트 경로.
pub const SETTINGS_CONFIG_ROUTE_PATH: &str = "/settings/config";

/// 설정 엔드포인트 CRUD 라우트 경로.
pub const SETTINGS_ENDPOINTS_ROUTE_PATH: &str = "/settings/endpoints";

/// 설정 모델 CRUD 라우트 경로.
pub const SETTINGS_MODELS_ROUTE_PATH: &str = "/settings/models";

/// 설정 API 키 저장·삭제 라우트 경로.
pub const SETTINGS_KEY_ITEM_ROUTE_PATH: &str = "/settings/keys/{endpoint}";

/// 프로젝트 규칙 파일 조회·저장 라우트 경로.
pub const SETTINGS_RULES_ROUTE_PATH: &str = "/settings/rules";
