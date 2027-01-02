//! 커맨드 표시 조립 시험. 에러 3종·대기·목록 문구가 로케일 키에서 나오는지 확인.

use snap_core::agent::chat::CommandEntry;
use snap_core::agent::chat::failed_text;
use snap_core::agent::chat::fill;
use snap_core::agent::chat::help_lines;
use snap_core::agent::chat::inquiry_now_text;
use snap_core::agent::chat::not_available_text;
use snap_core::agent::chat::queued_text;
use snap_core::agent::chat::unknown_command_text;
use snap_core::locale::chat::CHAT_COMMAND_ENTRY;
use snap_core::locale::chat::CHAT_COMMAND_FAILED;
use snap_core::locale::chat::CHAT_COMMAND_INQUIRY_NOW;
use snap_core::locale::chat::CHAT_COMMAND_NOT_AVAILABLE;
use snap_core::locale::chat::CHAT_COMMAND_QUEUED;
use snap_core::locale::chat::CHAT_COMMAND_UNKNOWN;
use snap_core::locale::chat::CHAT_COMMANDS_TITLE;

#[test]
fn unknown_command_text_fills_the_locale_format() {
    let text = unknown_command_text("model", &["models".to_owned(), "session".to_owned()]);

    assert_eq!(
        text,
        fill(CHAT_COMMAND_UNKNOWN.as_str(), &["model", "models, session"]),
        "the whole sentence comes from the locale key"
    );
    assert!(text.contains("model"), "the typed name is shown");
    assert!(
        text.contains("models, session"),
        "the candidates are listed"
    );
}

#[test]
fn not_available_text_fills_the_locale_format() {
    let text = not_available_text("/compact");

    assert_eq!(
        text,
        fill(CHAT_COMMAND_NOT_AVAILABLE.as_str(), &["/compact"]),
        "the whole sentence comes from the locale key"
    );
    assert!(text.contains("/compact"), "the command name is shown");
}

#[test]
fn failed_text_fills_the_locale_format() {
    let text = failed_text("세션 전환에 실패했습니다");

    assert_eq!(
        text,
        fill(CHAT_COMMAND_FAILED.as_str(), &["세션 전환에 실패했습니다"]),
        "the whole sentence comes from the locale key"
    );
    assert!(
        text.contains("세션 전환에 실패했습니다"),
        "the reason is shown"
    );
}

#[test]
fn queued_and_inquiry_notices_use_locale_keys() {
    assert_eq!(
        queued_text(2),
        fill(CHAT_COMMAND_QUEUED.as_str(), &["2"]),
        "the queue notice fills the count into the locale format"
    );
    assert_eq!(
        inquiry_now_text(),
        CHAT_COMMAND_INQUIRY_NOW,
        "the inquiry notice is the locale text itself"
    );
}

#[test]
fn help_lines_start_with_title_and_fill_entry_format() {
    let entries = vec![
        CommandEntry {
            name: "models".to_owned(),
            description: "모델 목록".to_owned(),
        },
        CommandEntry {
            name: "sessions".to_owned(),
            description: "세션 목록".to_owned(),
        },
    ];

    let lines = help_lines(&entries);

    assert_eq!(
        lines[0], CHAT_COMMANDS_TITLE,
        "the list starts with the title"
    );
    assert_eq!(lines.len(), 3, "one line per entry");
    assert_eq!(
        lines[1],
        fill(CHAT_COMMAND_ENTRY.as_str(), &["/models", "모델 목록"]),
        "the first entry line fills name and description into the locale format"
    );
    assert_eq!(
        lines[2],
        fill(CHAT_COMMAND_ENTRY.as_str(), &["/sessions", "세션 목록"]),
        "the last entry line follows the same format"
    );
}

#[test]
fn help_lines_without_entries_carry_only_the_title() {
    let lines = help_lines(&[]);

    assert_eq!(
        lines,
        vec![CHAT_COMMANDS_TITLE.to_owned()],
        "an empty list shows the title only"
    );
}
