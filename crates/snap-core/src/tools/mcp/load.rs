//! 사용자 설정 폴더에서 MCP 서버 선언을 읽는 창구.

use std::path::Path;

use crate::consts::mcp::MCP_SERVERS_FILE_NAME;
use crate::tools::mcp::decl::McpServerDecl;
use crate::tools::mcp::decl_parse::parse_decls;

/// 설정 폴더의 선언 파일 경로를 만듦.
#[must_use]
pub fn servers_path(config_dir: &Path) -> std::path::PathBuf {
    config_dir.join(MCP_SERVERS_FILE_NAME)
}

/// 선언 파일을 읽어 서버 선언 목록으로 만듦.
/// 파일 없음·읽기 실패·형식 오류는 빈 목록(선언 없이 그냥 통과).
#[must_use]
pub fn load_decls(config_dir: &Path) -> Vec<McpServerDecl> {
    let path = servers_path(config_dir);
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Vec::new();
    };
    let text = text.trim();
    if text.is_empty() {
        return Vec::new();
    }
    parse_decls(text)
}
