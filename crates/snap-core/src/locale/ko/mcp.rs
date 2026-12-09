//! 한국어 MCP 문구. 연결 실패·호출 실패·실행 오류 사유 한 줄 문구만 둠.

/// MCP 도구 연결 실패 문구.
pub const MCP_CONNECT_FAILED: &str = "MCP 서버에 연결하지 못했습니다";

/// MCP 도구 호출 실패 문구. 서버 오류를 그대로 담지 않고 이유 한 줄만 붙임.
pub const MCP_CALL_FAILED: &str = "MCP 도구 호출이 실패했습니다";

/// MCP 도구 결과 오류 문구. 서버가 오류 결과로 답했음을 밝힘.
pub const MCP_RESULT_ERROR: &str = "MCP 서버가 오류 결과를 돌려주었습니다";
