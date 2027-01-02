//! `jsonschema` 인자 검증·승인 `resource` 와일드카드·`edit_file`/`delete_file`/`move_file`/`grep` 시험.

use serde_json::json;
use snap_core::config::Config;
use snap_core::tools::Approval;
use snap_core::tools::BackgroundList;
use snap_core::tools::DeleteFile;
use snap_core::tools::EditFile;
use snap_core::tools::GrepText;
use snap_core::tools::MoveFile;
use snap_core::tools::RuleRow;
use snap_core::tools::Tool;
use snap_core::tools::ToolContext;
use snap_core::tools::ToolOutcome;
use snap_core::tools::matches_rule;
use snap_core::tools::validate_tool_arguments;
use tokio_util::sync::CancellationToken;

use crate::static_approver::StaticApprover;

#[test]
fn jsonschema_validates_tool_arguments() {
    assert!(validate_tool_arguments(&DeleteFile, &json!({ "path": "a.txt" })).is_ok());
    assert!(validate_tool_arguments(&DeleteFile, &json!({ "path": 123 })).is_err());
    assert!(validate_tool_arguments(&DeleteFile, &json!({})).is_err());
}

#[test]
fn approval_resource_supports_command_and_path_wildcards() {
    let cmd_rule = RuleRow {
        action: "run".to_owned(),
        resource: "cargo test*".to_owned(),
        effect: "allow".to_owned(),
    };
    assert!(matches_rule(&cmd_rule, "run", "cargo test -p snap-core"));
    assert!(!matches_rule(&cmd_rule, "run", "cargo build"));

    let path_rule = RuleRow {
        action: "write".to_owned(),
        resource: "src/*.rs".to_owned(),
        effect: "deny".to_owned(),
    };
    assert!(matches_rule(&path_rule, "write", "src/main.rs"));
    assert!(!matches_rule(&path_rule, "write", "docs/readme.md"));
}

#[tokio::test]
async fn edit_file_supports_edits_replace_all_and_relaxed_indent() {
    let dir = tempfile::tempdir().expect("tempdir");
    let file = dir.path().join("sample.txt");
    std::fs::write(&file, "foo\n    bar_line\nfoo\n").expect("write");

    let config: Config = serde_json::from_str("{}").expect("config");
    let approver = StaticApprover::new(Approval::Approved);
    let bg = BackgroundList::new();
    let ctx = ToolContext::new(
        dir.path(),
        dir.path(),
        &config,
        &approver,
        CancellationToken::new(),
        &bg,
    );

    let out = EditFile
        .execute(
            &ctx,
            &json!({
                "path": "sample.txt",
                "edits": [
                    { "old_string": "foo", "new_string": "baz", "replace_all": true },
                    { "old_string": "      bar_line", "new_string": "    qux_line" }
                ]
            }),
        )
        .await;
    match out {
        ToolOutcome::Success { content } => assert!(content.contains("```diff")),
        other => panic!("expected edit success with diff, got {other:?}"),
    }
    let after = std::fs::read_to_string(&file).expect("read");
    assert_eq!(after, "baz\n    qux_line\nbaz\n");
}

#[tokio::test]
async fn delete_move_and_grep_options_work_with_git_guard() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join("a.rs"), "HelloWorld\nsecond\n").expect("write a");
    std::fs::write(dir.path().join("b.txt"), "helloworld\n").expect("write b");

    let config: Config = serde_json::from_str("{}").expect("config");
    let approver = StaticApprover::new(Approval::Approved);
    let bg = BackgroundList::new();
    let ctx = ToolContext::new(
        dir.path(),
        dir.path(),
        &config,
        &approver,
        CancellationToken::new(),
        &bg,
    );

    let grep_out = GrepText
        .execute(
            &ctx,
            &json!({
                "pattern": "helloworld",
                "case_insensitive": true,
                "include_glob": "*.rs",
                "files_only": true
            }),
        )
        .await;
    match grep_out {
        ToolOutcome::Success { content } => {
            assert!(content.contains("a.rs"));
            assert!(!content.contains("b.txt"));
        }
        other => panic!("expected grep success, got {other:?}"),
    }

    let moved = MoveFile
        .execute(&ctx, &json!({ "from": "b.txt", "to": "c.txt" }))
        .await;
    assert!(matches!(moved, ToolOutcome::Success { .. }));
    assert!(dir.path().join("c.txt").exists());

    let deleted = DeleteFile.execute(&ctx, &json!({ "path": "c.txt" })).await;
    assert!(matches!(deleted, ToolOutcome::Success { .. }));
    assert!(!dir.path().join("c.txt").exists());

    let git_blocked = DeleteFile
        .execute(&ctx, &json!({ "path": ".git/config" }))
        .await;
    assert!(matches!(git_blocked, ToolOutcome::Failure { .. }));
}
