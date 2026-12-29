//! 도구 인자에서 대상 추출 및 결과 요약 헬퍼.

pub use crate::tools::tool_notice_types::ToolDetailHook;
pub use crate::tools::tool_notice_types::ToolNoticeDetail;

/// 도구 인자 JSON에서 표시용 핵심 대상(`path`·`command`·`query`·`url`·`pattern`)을 뽑음.
#[must_use]
pub fn extract_tool_target(arguments: &str) -> String {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(arguments) else {
        return String::new();
    };
    for key in ["path", "file_path", "command", "query", "url", "pattern"] {
        if let Some(s) = val.get(key).and_then(serde_json::Value::as_str)
            && !s.trim().is_empty()
        {
            return s.trim().chars().take(120).collect();
        }
    }
    String::new()
}

/// 도구 결과 본문을 UI 카드 요약용으로 최대 글자 수 내로 자름.
#[must_use]
pub fn summarize_tool_result(content: &str) -> String {
    let trimmed = content.trim();
    let mut chars = trimmed.chars();
    let head: String = chars.by_ref().take(400).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}
