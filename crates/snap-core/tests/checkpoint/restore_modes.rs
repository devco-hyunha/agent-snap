//! 체크포인트 3모드(`code`·`conversation`·`both`) 복원 단위 시험.

use serde_json::json;
use snap_core::consts::checkpoint::CHECKPOINT_MODE_BOTH;
use snap_core::consts::checkpoint::CHECKPOINT_MODE_CODE;
use snap_core::consts::checkpoint::CHECKPOINT_MODE_CONVERSATION;
use snap_core::locale::checkpoint::CHECKPOINT_RESTORE_BOTH_DONE;
use snap_core::locale::checkpoint::CHECKPOINT_RESTORE_CONVERSATION_DONE;
use snap_core::locale::checkpoint::CHECKPOINT_RESTORE_DONE;
use snap_core::tools::CheckpointStore;
use snap_core::tools::RestoreMode;
use snap_core::tools::parse_restore_mode;
use snap_core::tools::record_before_write;
use snap_core::tools::restore_with_mode;

use crate::approver::AllowAll;
use crate::materials::CheckpointMaterials;

#[test]
fn parses_restore_modes_with_code_default() {
    assert_eq!(
        parse_restore_mode(&json!({"action": "restore"})),
        Ok(RestoreMode::Code)
    );
    assert_eq!(
        parse_restore_mode(&json!({"action": "restore", "mode": CHECKPOINT_MODE_CODE})),
        Ok(RestoreMode::Code)
    );
    assert_eq!(
        parse_restore_mode(&json!({"action": "restore", "mode": CHECKPOINT_MODE_CONVERSATION})),
        Ok(RestoreMode::Conversation)
    );
    assert_eq!(
        parse_restore_mode(&json!({"action": "restore", "mode": CHECKPOINT_MODE_BOTH})),
        Ok(RestoreMode::Both)
    );
    assert!(parse_restore_mode(&json!({"action": "restore", "mode": "invalid"})).is_err());
}

#[test]
fn conversation_mode_keeps_files_and_reports_turn_index() {
    let materials = CheckpointMaterials::new();
    materials.write("note.txt", "v1");
    let store = CheckpointStore::new();
    let context = materials.context_with_async(&store, &AllowAll);
    record_before_write(&context, "snap checkpoint: write_file");
    store.record_with_turn("commit-turn-3".to_owned(), Some(3));
    materials.write("note.txt", "v2");

    let outcome = restore_with_mode(&context, RestoreMode::Conversation, None);
    let text = outcome.to_string();
    assert!(
        text.contains(CHECKPOINT_RESTORE_CONVERSATION_DONE.as_str()),
        "got: {text}"
    );
    assert!(
        text.contains("turn_index=3"),
        "includes latest turn index: {text}"
    );
    assert_eq!(materials.read("note.txt"), "v2", "files stay untouched");
}

#[test]
fn code_and_both_modes_restore_files() {
    let materials = CheckpointMaterials::new();
    materials.write("note.txt", "v1");
    let store = CheckpointStore::new();
    let context = materials.context_with_async(&store, &AllowAll);
    record_before_write(&context, "snap checkpoint: write_file");
    materials.write("note.txt", "v2");

    let code = restore_with_mode(&context, RestoreMode::Code, None);
    assert!(code.to_string().contains(CHECKPOINT_RESTORE_DONE.as_str()));
    assert_eq!(materials.read("note.txt"), "v1");

    materials.write("note.txt", "v3");
    let both = restore_with_mode(&context, RestoreMode::Both, Some(2));
    let both_text = both.to_string();
    assert!(
        both_text.contains(CHECKPOINT_RESTORE_BOTH_DONE.as_str()),
        "got: {both_text}"
    );
    assert!(both_text.contains("turn_index=2"), "got: {both_text}");
    assert_eq!(materials.read("note.txt"), "v1");
}
