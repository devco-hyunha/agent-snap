//! 승인 프롬프트 표시 항목 시험. 표시 항목 3종이 그대로 실리고 문구가 로케일 키임을 확인.

use snap_core::agent::chat::approval_prompt_of;
use snap_core::agent::chat::approval_prompt_text;
use snap_core::locale::chat::CHAT_APPROVAL_CHOICES_LABEL;
use snap_core::locale::chat::CHAT_APPROVAL_ONCE;
use snap_core::locale::chat::CHAT_APPROVAL_REASON_LABEL;
use snap_core::locale::chat::CHAT_APPROVAL_REJECT;
use snap_core::locale::chat::CHAT_APPROVAL_SESSION;
use snap_core::locale::chat::CHAT_APPROVAL_TITLE;
use snap_core::locale::chat::CHAT_APPROVAL_WORKING_DIR_LABEL;
use snap_core::tools::ApprovalAction;

/// 표시 항목 확인용 동작 단위.
fn action() -> ApprovalAction {
    ApprovalAction {
        description: "명령 실행".to_owned(),
        action_key: "command-run".to_owned(),
        tool_name: "run_command".to_owned(),
        command: "echo 한·글자 100% & dir".to_owned(),
        working_dir: "C:\\Workspace\\agent-snap".to_owned(),
    }
}

#[test]
fn prompt_carries_the_target_verbatim() {
    let source = action();

    let prompt = approval_prompt_of(&source);

    assert_eq!(
        prompt.target, source.command,
        "prompt shows the command string verbatim"
    );
    assert_eq!(
        prompt.working_dir, source.working_dir,
        "prompt shows the working directory verbatim"
    );
}

#[test]
fn prompt_carries_a_single_reason_line() {
    let source = action();

    let prompt = approval_prompt_of(&source);

    assert_eq!(
        prompt.reason, source.description,
        "reason line comes from the action description"
    );
    assert!(!prompt.reason.contains('\n'), "reason stays a single line");
}

#[test]
fn prompt_offers_locale_key_choices() {
    let prompt = approval_prompt_of(&action());

    assert_eq!(
        prompt.choices,
        vec![
            CHAT_APPROVAL_ONCE.to_owned(),
            CHAT_APPROVAL_SESSION.to_owned(),
            CHAT_APPROVAL_REJECT.to_owned()
        ],
        "choices come from locale keys in display order"
    );
}

#[test]
fn prompt_text_uses_locale_keys_only() {
    let prompt = approval_prompt_of(&action());

    let text = approval_prompt_text(&prompt);

    for key in [
        CHAT_APPROVAL_TITLE,
        CHAT_APPROVAL_REASON_LABEL,
        CHAT_APPROVAL_WORKING_DIR_LABEL,
        CHAT_APPROVAL_CHOICES_LABEL,
    ] {
        assert!(
            text.contains(key.as_str()),
            "text shows the locale key: {key}"
        );
    }
    assert!(
        text.contains(&prompt.target),
        "text shows the target verbatim"
    );
    assert!(
        text.contains(&prompt.working_dir),
        "text shows the working directory verbatim"
    );
    for choice in &prompt.choices {
        assert!(text.contains(choice), "text shows the choice: {choice}");
    }
}

#[test]
fn prompt_text_lists_every_choice_on_its_own_line() {
    let prompt = approval_prompt_of(&action());

    let text = approval_prompt_text(&prompt);
    let choice_lines = text.lines().filter(|line| line.starts_with("- ")).count();

    assert_eq!(
        choice_lines,
        prompt.choices.len(),
        "each choice gets its own line"
    );
}
