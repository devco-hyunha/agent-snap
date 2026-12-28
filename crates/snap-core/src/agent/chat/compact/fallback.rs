//! 압축용 구조화 요약 폴백. 모델 호출 없이 메시지에서 템플릿 절 5종을 채워 요약을 만듦.
//! 상한 토큰 수에 맞춰 본문 조각을 글자 경계에서 자르고 비밀 조각은 가림.

use crate::agent::chat::compact::summary::TEMPLATE_SECTIONS;
use crate::agent::types::RecordedMessage;
use crate::agent::types::Role;
use crate::locale::compact::COMPACT_CONSTRAINT_MARKERS;
use crate::session::estimate_prompt_tokens;
use crate::session::redact_text;

/// 한 절에 담을 최대 글자 수 기본값.
const DEFAULT_EXCERPT_CHARS: usize = 120;

/// 메시지 목록을 템플릿 5절 구조화 요약으로 압축함. 창 한도 안에 들도록 절 길이를 단계적으로 줄임.
#[must_use]
pub fn template_summary_of(messages: &[RecordedMessage], max_tokens: u64) -> String {
    let goal = first_text(messages, Role::User);
    let decisions = constraint_excerpt(messages);
    let status = last_text(messages);
    for limit in [DEFAULT_EXCERPT_CHARS, 60, 24, 8, 0] {
        let candidate = format_sections(
            &excerpt(&goal, limit),
            &excerpt(&decisions, limit),
            &excerpt(&status, limit),
        );
        if estimate_prompt_tokens(&[&candidate]) <= max_tokens {
            return candidate;
        }
    }
    TEMPLATE_SECTIONS
        .iter()
        .map(|section| format!("## {section}\n-"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// 템플릿 절 5종을 채운 요약 문자열을 만듦.
fn format_sections(goal: &str, decisions: &str, status: &str) -> String {
    let goal = non_empty(goal);
    let decisions = non_empty(decisions);
    let status = non_empty(status);
    format!(
        "## {}\n{goal}\n## {}\n{decisions}\n## {}\n{status}\n## {}\n-\n## {}\n-",
        TEMPLATE_SECTIONS[0],
        TEMPLATE_SECTIONS[1],
        TEMPLATE_SECTIONS[2],
        TEMPLATE_SECTIONS[3],
        TEMPLATE_SECTIONS[4],
    )
}

/// 빈 문자열이면 자리 표시자를 돌려줌.
fn non_empty(text: &str) -> &str {
    let trimmed = text.trim();
    if trimmed.is_empty() { "-" } else { trimmed }
}

/// 지정한 역할의 첫 비어 있지 않은 메시지 본문(가림 적용).
fn first_text(messages: &[RecordedMessage], role: Role) -> String {
    messages
        .iter()
        .find(|m| m.role == role && !m.content.trim().is_empty())
        .map(|m| redact_text(m.content.trim()))
        .unwrap_or_default()
}

/// 마지막 비어 있지 않은 대화 메시지 본문(가림 적용).
fn last_text(messages: &[RecordedMessage]) -> String {
    messages
        .iter()
        .rev()
        .find(|m| m.role != Role::System && !m.content.trim().is_empty())
        .map(|m| redact_text(m.content.trim()))
        .unwrap_or_default()
}

/// 제약 마커를 포함한 행들을 한 줄로 모음(가림 적용).
fn constraint_excerpt(messages: &[RecordedMessage]) -> String {
    let hits: Vec<String> = messages
        .iter()
        .filter(|m| m.role != Role::System)
        .filter(|m| {
            COMPACT_CONSTRAINT_MARKERS
                .iter()
                .any(|marker| m.content.contains(marker))
        })
        .map(|m| redact_text(m.content.trim()))
        .collect();
    hits.join(" / ")
}

/// 글자 수 상한에 맞춰 한 줄 조각으로 자름.
fn excerpt(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return "-".to_owned();
    }
    let single: String = text.lines().map(str::trim).collect::<Vec<_>>().join(" ");
    let mut out = String::new();
    for ch in single.chars().take(max_chars) {
        out.push(ch);
    }
    out
}
