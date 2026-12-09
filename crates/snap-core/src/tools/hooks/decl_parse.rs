//! AGENTS.md 안 훅 선언 블록 파싱. 표식 안 JSON 한 덩어리를 선언 목록으로 옮김.

use serde_json::Value;

use crate::consts::hooks::HOOKS_BLOCK_BEGIN;
use crate::consts::hooks::HOOKS_BLOCK_END;
use crate::tools::hooks::decl::HookDecl;
use crate::tools::hooks::decl::HookEntry;

/// 원문에서 훅 선언 목록을 읽음. 표식 블록이 없거나 형식이 맞지 않으면 빈 목록(훅 없이 통과).
#[must_use]
pub fn parse_hooks(text: &str) -> Vec<HookDecl> {
    let Some(block) = extract_block(text) else {
        return Vec::new();
    };
    let Ok(parsed) = serde_json::from_str::<Value>(block) else {
        return Vec::new();
    };
    parse_decls(&parsed)
}

/// 표식 안 블록 글자를 찾음. 시작 표식이 없거나 끝 표식이 없으면 없음.
fn extract_block(text: &str) -> Option<&str> {
    let start = text.find(HOOKS_BLOCK_BEGIN)? + HOOKS_BLOCK_BEGIN.len();
    let end = text[start..].find(HOOKS_BLOCK_END)? + start;
    Some(text[start..end].trim())
}

/// JSON 값에서 선언 목록을 옮김. 모양이 맞지 않는 항목은 건너뜀.
fn parse_decls(parsed: &Value) -> Vec<HookDecl> {
    let Some(items) = parsed.as_array() else {
        return Vec::new();
    };
    items.iter().filter_map(decl_of).collect()
}

/// 선언 한 덩어리를 옮김. 이벤트 이름이 없거나 훅 목록이 비면 없음.
fn decl_of(item: &Value) -> Option<HookDecl> {
    let event = item.get("event")?.as_str()?.trim();
    let entries = item.get("hooks")?.as_array()?;
    let hooks: Vec<HookEntry> = entries.iter().filter_map(entry_of).collect();
    if event.is_empty() || hooks.is_empty() {
        return None;
    }
    Some(HookDecl {
        event: event.to_owned(),
        hooks,
    })
}

/// 훅 하나를 옮김. 스크립트가 없거나 빈 값이면 없음.
fn entry_of(item: &Value) -> Option<HookEntry> {
    let script = item.get("script")?.as_str()?.trim();
    if script.is_empty() {
        return None;
    }
    let timeout_seconds = item
        .get("timeout_seconds")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    Some(HookEntry {
        script: script.to_owned(),
        timeout_seconds,
    })
}
