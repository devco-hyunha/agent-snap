//! 1단 압축. 오래된 도구 출력 잘라내기. 모델 호출 없음(결정 71 코어 1).
//! 호출 신원(이름·인자)과 오류 상태, 스필 참조는 보존하고 결과 본문만 자름.

use crate::agent::chat::compact::limits::PruneLimits;
use crate::agent::types::RecordedMessage;
use crate::agent::types::Role;

/// 1단 압축 결과. 잘린 도구 결과 수와 새 메시지 목록.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PruneResult {
    /// 잘라낸 도구 결과 수. 0이면 아무것도 안 잘림.
    pub pruned: usize,

    /// 잘라내기 뒤 메시지 목록. 순서와 개수는 원본과 같음.
    pub messages: Vec<RecordedMessage>,
}

/// 오래된 도구 결과를 잘라냄. 최근 꼬리는 건드리지 않음(모델 호출 없음).
/// 앞줄 호출 표시(`tool_call_id:` 행)는 잘림 기준에서 빼고 원문 그대로 보존한다.
/// 잘린 자리에는 잘림 표시 줄을 넣는다(원문에 없으면 새로 추가).
/// 꼬리 보존은 글자 수가 아니라 최근 꼬리 메시지 수로만 정함(리서치 질문 1 채택 형).
#[must_use]
pub fn prune_old_tool_outputs(messages: &[RecordedMessage], limits: &PruneLimits) -> PruneResult {
    let tail_start = messages.len().saturating_sub(limits.tail_messages);
    let mut pruned = 0usize;
    let out: Vec<RecordedMessage> = messages
        .iter()
        .enumerate()
        .map(|(index, message)| {
            if index < tail_start && message.role == Role::Tool {
                pruned += 1;
                RecordedMessage::new(Role::Tool, &shorten(&message.content, limits), &[])
            } else {
                message.clone()
            }
        })
        .collect();
    PruneResult {
        pruned,
        messages: out,
    }
}

/// 도구 결과 본문을 앞·뒤 보존 구간으로 줄임. 상한 이하이면 그대로.
/// 첫 줄(호출 표시 행)은 항상 보존하고 본문부터 자른다.
/// 잘린 뒤에는 잘림 표시를 한 줄로 덧붙인다.
fn shorten(content: &str, limits: &PruneLimits) -> String {
    let Some(first_break) = content.find('\n') else {
        return keep_within(content, limits);
    };
    let (first_line, rest) = content.split_at(first_break + 1);
    if rest.chars().count() <= limits.min_chars {
        return content.to_owned();
    }
    let total = limits.head_chars + limits.tail_chars;
    if rest.chars().count() <= total {
        return content.to_owned();
    }
    let head: String = rest.chars().take(limits.head_chars).collect();
    let tail: String = rest
        .chars()
        .skip(rest.chars().count() - limits.tail_chars)
        .collect();
    let dropped = rest.chars().count() - total;
    format!(
        "{first_line}{head}\n{tail}\n{} {dropped}",
        crate::locale::tools::TOOL_TRUNCATED_MARK
    )
}

/// 줄 바꿈이 없는 본문은 통째로 앞·뒤 보존 구간으로 자름.
fn keep_within(content: &str, limits: &PruneLimits) -> String {
    let chars: Vec<char> = content.chars().collect();
    let total = limits.head_chars + limits.tail_chars;
    if chars.len() <= limits.min_chars || chars.len() <= total {
        return content.to_owned();
    }
    let head: String = chars.iter().take(limits.head_chars).collect();
    let tail: String = chars.iter().skip(chars.len() - limits.tail_chars).collect();
    let dropped = chars.len() - total;
    format!(
        "{head}\n{tail}\n{} {dropped}",
        crate::locale::tools::TOOL_TRUNCATED_MARK
    )
}
