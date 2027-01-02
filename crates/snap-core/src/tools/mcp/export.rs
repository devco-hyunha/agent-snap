//! 공유 허용된 MCP 서버 선언만 비밀 값을 제거해 프로젝트 `.snap/mcp.jsonc`로 내보냄.

use std::path::Path;
use std::path::PathBuf;

use serde_json::Map;
use serde_json::Value;

use crate::consts::agent::PROJECT_SNAP_DIR_NAME;
use crate::jsonc::write_text_atomic;
use crate::tools::approval::has_secret_fragment;
use crate::tools::mcp::decl::McpServerDecl;

/// 프로젝트 공유 MCP 선언 파일 이름.
pub const PROJECT_MCP_FILE_NAME: &str = "mcp.jsonc";

/// 프로젝트 공유 MCP 선언 파일 경로 계산.
#[must_use]
pub fn project_mcp_path(project_dir: &Path) -> PathBuf {
    project_dir
        .join(PROJECT_SNAP_DIR_NAME)
        .join(PROJECT_MCP_FILE_NAME)
}

/// `shareable == true`인 서버만 비밀 값(`headers`·비밀 조각 포함 `env`)을 제거해 원자 저장.
pub fn export_shareable_decls(
    decls: &[McpServerDecl],
    project_dir: &Path,
) -> Result<usize, String> {
    let exported: Vec<Value> = decls
        .iter()
        .filter(|d| d.shareable)
        .map(sanitize_for_export)
        .collect();
    let count = exported.len();
    let json = serde_json::to_string_pretty(&Value::Array(exported))
        .map_err(|e| format!("MCP export 직렬화 실패: {e}"))?;
    let path = project_mcp_path(project_dir);
    write_text_atomic(&path, &format!("{json}\n"))
        .map_err(|e| format!("MCP export 저장 실패: {e}"))?;
    Ok(count)
}

/// 단일 선언에서 비밀 헤더와 비밀 조각이 섞인 환경 변수를 제외한 JSON 객체 생성.
fn sanitize_for_export(decl: &McpServerDecl) -> Value {
    let mut obj = Map::new();
    obj.insert("name".to_owned(), Value::String(decl.name.clone()));
    obj.insert(
        "transport".to_owned(),
        Value::String(decl.transport.clone()),
    );
    if !decl.command.is_empty() {
        obj.insert("command".to_owned(), Value::String(decl.command.clone()));
    }
    if !decl.args.is_empty() {
        let args = decl.args.iter().cloned().map(Value::String).collect();
        obj.insert("args".to_owned(), Value::Array(args));
    }
    let safe_env: Map<String, Value> = decl
        .env
        .iter()
        .filter(|(k, v)| !is_secret_key(k) && !has_secret_fragment(v))
        .map(|(k, v)| (k.clone(), Value::String(v.clone())))
        .collect();
    if !safe_env.is_empty() {
        obj.insert("env".to_owned(), Value::Object(safe_env));
    }
    if !decl.url.is_empty() {
        obj.insert("url".to_owned(), Value::String(decl.url.clone()));
    }
    obj.insert(
        "approval_mode".to_owned(),
        Value::String(decl.approval_mode.clone()),
    );
    obj.insert("shareable".to_owned(), Value::Bool(true));
    Value::Object(obj)
}

/// 환경 변수 키 이름이 비밀 키 계열인지 판별.
fn is_secret_key(key: &str) -> bool {
    let upper = key.to_ascii_uppercase();
    upper.contains("KEY")
        || upper.contains("TOKEN")
        || upper.contains("SECRET")
        || upper.contains("PASSWORD")
        || upper.contains("AUTH")
}
