//! 커맨드 표시 조립. 에러 3종·대기·목록을 보여 줄 조각으로 만듦.
//! 출력은 하지 않고 문구는 전부 로케일 키만 씀. 콘솔 배치는 호출부, 압축 알림 문구는 `compact/notice`가 맡음.

use crate::consts::chat::COMMAND_PREFIX;
use crate::locale::chat::CHAT_COMMAND_ENTRY;
use crate::locale::chat::CHAT_COMMAND_FAILED;
use crate::locale::chat::CHAT_COMMAND_INQUIRY_NOW;
use crate::locale::chat::CHAT_COMMAND_NOT_AVAILABLE;
use crate::locale::chat::CHAT_COMMAND_QUEUED;
use crate::locale::chat::CHAT_COMMAND_UNKNOWN;
use crate::locale::chat::CHAT_COMMANDS_TITLE;

/// 보여 줄 커맨드 안내 한 줄. 이름과 설명을 함께 담음.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandEntry {
    /// 커맨드 이름(접두 포함 원문).
    pub name: String,

    /// 설명 한 줄.
    pub description: String,
}

/// 문구 한 건을 값으로 채움. 로케일 키는 `{}` 슬롯을 값 순서대로 하나씩 채움.
/// 제품·시험이 같은 정본을 쓴다(복제 금지).
#[must_use]
pub fn fill(template: &str, values: &[&str]) -> String {
    let mut text = String::with_capacity(template.len());
    let mut rest = template;
    let mut index = 0;
    while let Some(position) = rest.find("{}") {
        text.push_str(&rest[..position]);
        if let Some(value) = values.get(index) {
            text.push_str(value);
        }
        index += 1;
        rest = &rest[position + 2..];
    }
    text.push_str(rest);
    text
}

/// 오타 커맨드 표시 문구. 형식 전체가 로케일 키 값이고, 이름·후보 목록만 자리 채움.
#[must_use]
pub fn unknown_command_text(name: &str, candidates: &[String]) -> String {
    fill(
        CHAT_COMMAND_UNKNOWN.as_str(),
        &[name, &candidates.join(", ")],
    )
}

/// 미제공(실행 불가) 커맨드 표시 문구. 커맨드 이름만 자리 채움.
#[must_use]
pub fn not_available_text(name: &str) -> String {
    fill(CHAT_COMMAND_NOT_AVAILABLE.as_str(), &[name])
}

/// 실행 실패 표시 문구. 실패 이유만 자리 채움.
#[must_use]
pub fn failed_text(reason: &str) -> String {
    fill(CHAT_COMMAND_FAILED.as_str(), &[reason])
}

/// 응답 중 큐잉 대기 표시 문구. 대기 개수만 자리 채움.
#[must_use]
pub fn queued_text(queued: usize) -> String {
    fill(CHAT_COMMAND_QUEUED.as_str(), &[&queued.to_string()])
}

/// 조회성 즉시 실행 표시 문구.
#[must_use]
pub fn inquiry_now_text() -> String {
    CHAT_COMMAND_INQUIRY_NOW.to_owned()
}

/// `/help` 커맨드 목록 표시 문구 목록. 제목과 항목 줄을 순서대로 담음.
#[must_use]
pub fn help_lines(entries: &[CommandEntry]) -> Vec<String> {
    let mut lines = vec![CHAT_COMMANDS_TITLE.to_owned()];
    for entry in entries {
        lines.push(fill(
            CHAT_COMMAND_ENTRY.as_str(),
            &[
                &format!("{COMMAND_PREFIX}{}", entry.name),
                &entry.description,
            ],
        ));
    }
    lines
}
