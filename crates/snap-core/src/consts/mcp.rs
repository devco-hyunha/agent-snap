//! MCP 확장 상수. 선언 파일 이름·전송 이름·승인 모드 이름·도구 이름 접미·동작 단위만.

/// 사용자 설정 폴더의 MCP 서버 선언 파일 이름.
pub const MCP_SERVERS_FILE_NAME: &str = "mcp_servers.jsonc";

/// 전송 종류 이름: 자식 프로세스(stdio).
pub const MCP_TRANSPORT_STDIO: &str = "stdio";

/// 전송 종류 이름: 원격(Streamable HTTP).
pub const MCP_TRANSPORT_REMOTE: &str = "remote";

/// 서버별 승인 모드 이름: 허용 목록(읽기 자동 통과, 쓰기·명령 규칙 반영).
pub const MCP_APPROVAL_ALLOW_LIST: &str = "allow_list";

/// 서버별 승인 모드 이름: 쓰기만 물어봄.
pub const MCP_APPROVAL_ASK_WRITES: &str = "ask_writes";

/// 서버별 승인 모드 이름: 전부 물어봄.
pub const MCP_APPROVAL_ASK_ALL: &str = "ask_all";

/// 도구 단위 규칙의 와일드카드 접미(`서버이름_*`). 도구 이름 접두 매칭에 씀.
pub const MCP_TOOL_WILDCARD_SUFFIX: char = '*';

/// 승인 규칙 테이블에 쓰는 MCP 도구 동작 단위 이름(규칙의 `action` 열 값).
pub const MCP_TOOL_ACTION: &str = "mcp-tool";

/// MCP 도구 호출 시간 상한 초. 웹 업로드 시간 상한(120초)과 같은 값을 씀.
pub const MCP_CALL_TIMEOUT_SECONDS: u64 = 120;

/// MCP 서버 연결 준비 대기 상한 초. 핸드셰이크 무기한 대기를 막음.
pub const MCP_CONNECT_TIMEOUT_SECONDS: u64 = 30;
