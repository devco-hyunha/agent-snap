//! 서버별 승인 모드 3종 판별. 모드 이름과 도구 쓰기 힌트로 승인 대상을 정함.
//!
//! `allow_list`는 쓰기 도구만 승인, `ask_writes`는 쓰기 도구만 승인, `ask_all`은 전부 승인.
//! 모드 표 밖 값은 `allow_list`로 둠.

use crate::consts::mcp::MCP_APPROVAL_ALLOW_LIST;
use crate::consts::mcp::MCP_APPROVAL_ASK_ALL;
use crate::consts::mcp::MCP_APPROVAL_ASK_WRITES;

/// 서버 승인 모드 3종. 선언 파일의 모드 이름을 이 값으로 옮김.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerApprovalMode {
    /// 허용 목록: 읽기 도구는 자동 통과, 쓰기 도구는 승인 대상.
    AllowList,

    /// 쓰기만 물어봄: 읽기 도구는 자동 통과, 쓰기 도구는 승인 대상.
    AskWrites,

    /// 전부 물어봄: 모든 도구를 승인 대상.
    AskAll,
}

/// 모드 이름 문자열을 모드 값으로 옮김. 표 밖 값은 허용 목록.
#[must_use]
pub fn mode_of_name(name: &str) -> ServerApprovalMode {
    if name == MCP_APPROVAL_ASK_ALL {
        return ServerApprovalMode::AskAll;
    }
    if name == MCP_APPROVAL_ASK_WRITES {
        return ServerApprovalMode::AskWrites;
    }
    if name == MCP_APPROVAL_ALLOW_LIST {
        return ServerApprovalMode::AllowList;
    }
    ServerApprovalMode::AllowList
}

/// 도구 하나의 승인 여부. 모드와 서버가 밝힌 쓰기 힌트로 정함.
#[must_use]
pub const fn approval_target(mode: ServerApprovalMode, tool_writes: bool) -> bool {
    // 쓰기 두 모드는 쓰기 도구만, 전부 물어봄은 무조건 승인 대상.
    match mode {
        ServerApprovalMode::AllowList => tool_writes,
        ServerApprovalMode::AskWrites => tool_writes,
        ServerApprovalMode::AskAll => true,
    }
}
