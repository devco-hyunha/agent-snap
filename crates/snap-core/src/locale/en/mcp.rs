//! 영어 MCP 문구. 연결 실패·호출 실패·실행 오류 사유 한 줄 문구만 둠.

/// MCP 도구 연결 실패 문구.
pub const MCP_CONNECT_FAILED: &str = "Could not connect to the MCP server";

/// MCP 도구 호출 실패 문구. 서버 오류를 그대로 담지 않고 이유 한 줄만 붙임.
pub const MCP_CALL_FAILED: &str = "The MCP tool call failed";

/// MCP 도구 결과 오류 문구. 서버가 오류 결과로 답했음을 밝힘.
pub const MCP_RESULT_ERROR: &str = "The MCP server returned an error result";
