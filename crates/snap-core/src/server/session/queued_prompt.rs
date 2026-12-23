//! 중간 지시 큐와 원본 과제를 이어 다음 턴 과제 문장을 만듦.
//! 큐가 비어 있으면 원본 그대로이고, 쌓인 지시가 있으면 표시 문구와 함께 앞에 붙임.

use crate::locale::agent::QUEUED_MESSAGES_MARK;

/// 원본 과제와 중간 지시를 이어 다음 턴 과제를 만듦. 지시가 없으면 원본 그대로.
#[must_use]
pub fn join_queued(prompt: &str, queued: &[String]) -> String {
    if queued.is_empty() {
        return prompt.to_owned();
    }
    let mut task = String::from(QUEUED_MESSAGES_MARK);
    for message in queued {
        task.push_str("\n- ");
        task.push_str(message);
    }
    task.push('\n');
    task.push_str(prompt);
    task
}
