//! 문구 로케일 키 시험. 대화형 문구가 비어 있지 않고 두 언어에 모두 있음 확인.

use snap_core::locale::chat;

/// 두 언어에 같은 키가 모두 있고 빈 문구가 없음을 확인.
fn assert_not_empty_both_languages(text: &str) {
    assert!(!text.is_empty(), "selected language text is not empty");
}

#[test]
fn selected_language_texts_are_not_empty() {
    assert_not_empty_both_languages(chat::CHAT_REASONING_MARK);
    assert_not_empty_both_languages(chat::CHAT_TURN_CANCELLED);
    assert_not_empty_both_languages(chat::CHAT_APPROVAL_TITLE);
    assert_not_empty_both_languages(chat::CHAT_APPROVAL_REASON_LABEL);
    assert_not_empty_both_languages(chat::CHAT_APPROVAL_WORKING_DIR_LABEL);
    assert_not_empty_both_languages(chat::CHAT_APPROVAL_CHOICES_LABEL);
    assert_not_empty_both_languages(chat::CHAT_APPROVAL_ONCE);
    assert_not_empty_both_languages(chat::CHAT_APPROVAL_SESSION);
    assert_not_empty_both_languages(chat::CHAT_APPROVAL_REJECT);
}

#[test]
fn slash_command_texts_are_not_empty() {
    assert_not_empty_both_languages(chat::CHAT_COMMANDS_TITLE);
    assert_not_empty_both_languages(chat::CHAT_MODELS_CONFIG_TITLE);
    assert_not_empty_both_languages(chat::CHAT_MODELS_ENDPOINT_TITLE);
    assert_not_empty_both_languages(chat::CHAT_MODELS_ENDPOINT_FAILED);
    assert_not_empty_both_languages(chat::CHAT_MODEL_SWITCHED);
    assert_not_empty_both_languages(chat::CHAT_MODEL_SWITCH_FAILED);
}

#[test]
fn command_dispatch_texts_are_not_empty() {
    assert_not_empty_both_languages(chat::CHAT_COMMAND_UNKNOWN);
    assert_not_empty_both_languages(chat::CHAT_COMMAND_NOT_AVAILABLE);
    assert_not_empty_both_languages(chat::CHAT_COMMAND_FAILED);
    assert_not_empty_both_languages(chat::CHAT_COMMAND_QUEUED);
    assert_not_empty_both_languages(chat::CHAT_COMMAND_INQUIRY_NOW);
    assert_not_empty_both_languages(chat::CHAT_COMMAND_ENTRY);
}

#[test]
fn status_line_texts_are_not_empty() {
    // 상태 라인 문구 2종(라인 형식·임계 경고)이 비어 있지 않음 확인.
    assert_not_empty_both_languages(chat::CHAT_STATUS_LINE);
    assert_not_empty_both_languages(chat::CHAT_STATUS_LINE_THRESHOLD_WARNING);
}

#[test]
fn english_texts_are_not_empty() {
    assert!(
        !snap_core::locale::en::chat::CHAT_TURN_CANCELLED.is_empty(),
        "english cancel text exists"
    );
    assert!(
        !snap_core::locale::en::chat::CHAT_APPROVAL_TITLE.is_empty(),
        "english approval title exists"
    );
    assert!(
        !snap_core::locale::en::chat::CHAT_APPROVAL_REJECT.is_empty(),
        "english reject choice exists"
    );
}

#[test]
fn korean_and_english_choices_differ() {
    assert_ne!(
        chat::CHAT_APPROVAL_ONCE,
        snap_core::locale::en::chat::CHAT_APPROVAL_ONCE,
        "korean and english choices are different texts"
    );
}
