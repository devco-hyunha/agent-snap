//! 선언 파일 JSONC를 서버 선언 목록으로 옮기는 파싱.

use serde_json::Value;

use crate::consts::mcp::MCP_APPROVAL_ALLOW_LIST;
use crate::consts::mcp::MCP_TRANSPORT_REMOTE;
use crate::consts::mcp::MCP_TRANSPORT_STDIO;
use crate::tools::mcp::decl::McpServerDecl;

/// 선언 파일 텍스트를 서버 선언 목록으로 옮김. 형식이 맞지 않는 항목은 건너뜀.
#[must_use]
pub fn parse_decls(text: &str) -> Vec<McpServerDecl> {
    let Ok(value) = crate::jsonc::parse_jsonc(text) else {
        return Vec::new();
    };
    parse_array(&value)
}

/// 최상위 배열에서 선언 하나씩 옮김.
fn parse_array(value: &Value) -> Vec<McpServerDecl> {
    let Some(items) = value.as_array() else {
        return Vec::new();
    };
    items.iter().filter_map(decl_of).collect()
}

/// 선언 한 덩어리를 옮김. 이름이 없거나 전송 종류가 표 밖이면 없음.
fn decl_of(item: &Value) -> Option<McpServerDecl> {
    let name = item.get("name")?.as_str()?.trim();
    let transport = item.get("transport")?.as_str()?.trim();
    if name.is_empty() {
        return None;
    }
    // 전송 종류가 표 밖이면 건너뜀.
    if transport != MCP_TRANSPORT_STDIO && transport != MCP_TRANSPORT_REMOTE {
        return None;
    }
    let command = if transport == MCP_TRANSPORT_REMOTE {
        String::new()
    } else {
        item.get("command")?.as_str()?.trim().to_owned()
    };
    if command.is_empty() && transport == MCP_TRANSPORT_STDIO {
        return None;
    }
    let url = if transport == MCP_TRANSPORT_REMOTE {
        item.get("url")?.as_str()?.trim().to_owned()
    } else {
        String::new()
    };
    if url.is_empty() && transport == MCP_TRANSPORT_REMOTE {
        return None;
    }
    Some(McpServerDecl {
        name: name.to_owned(),
        transport: transport.to_owned(),
        command,
        url,
        approval_mode: item
            .get("approval_mode")
            .and_then(Value::as_str)
            .unwrap_or(MCP_APPROVAL_ALLOW_LIST)
            .trim()
            .to_owned(),
    })
}
