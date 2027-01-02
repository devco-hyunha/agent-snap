//! 다종 `@` 컨텍스트 서버 주입 조립 및 총 바이트 예산 적용.

pub mod code;
pub mod folder;
pub mod rules;
pub mod session;
pub mod types;
pub mod url;

use std::path::Path;

pub use types::ContextItem;
pub use url::is_public_ip;
pub use url::is_safe_public_url;

use crate::consts::server::CONTEXT_FILES_MAX_COUNT;
use crate::server::session::context_inject::code::inject_diff;
use crate::server::session::context_inject::code::inject_symbol;
use crate::server::session::context_inject::code::inject_terminal;
use crate::server::session::context_inject::folder::inject_folder;
use crate::server::session::context_inject::rules::inject_rules;
use crate::server::session::context_inject::session::inject_session;
use crate::server::session::context_inject::url::inject_url;

/// 다종 `@` 컨텍스트 전체 총 바이트 상한(128 KiB).
const CONTEXT_ITEMS_TOTAL_MAX_BYTES: usize = 128 * 1024;

/// `context_items` 목록을 검증·해석해 총 바이트 예산 안에서 과제 앞에 주입.
pub async fn prepend_context_items(
    working_dir: &Path,
    task: &str,
    items: &[ContextItem],
) -> String {
    if items.is_empty() {
        return task.to_owned();
    }
    let mut blocks = Vec::new();
    let mut used_bytes = 0usize;
    for item in items.iter().take(CONTEXT_FILES_MAX_COUNT) {
        let block = match item {
            ContextItem::Folder { path } => inject_folder(working_dir, path),
            ContextItem::Diff { path } => inject_diff(working_dir, path.as_deref()),
            ContextItem::Symbol { query, path } => {
                inject_symbol(working_dir, query, path.as_deref())
            }
            ContextItem::Terminal {
                snapshot,
                tail_lines,
            } => inject_terminal(snapshot.as_deref(), *tail_lines),
            ContextItem::Url { url } => inject_url(url).await,
            ContextItem::Rules { path } => inject_rules(working_dir, path.as_deref()),
            ContextItem::Session {
                session_id,
                project,
            } => inject_session(working_dir, session_id, project.as_deref()),
        };
        if let Some(text) = block {
            if used_bytes.saturating_add(text.len()) > CONTEXT_ITEMS_TOTAL_MAX_BYTES {
                break;
            }
            used_bytes += text.len();
            blocks.push(text);
        }
    }
    if blocks.is_empty() {
        return task.to_owned();
    }
    format!("{}\n\n{task}", blocks.join("\n\n"))
}
