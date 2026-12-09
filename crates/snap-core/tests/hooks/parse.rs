//! 훅 선언 파싱 시험. 표식 블록 읽기·없으면 통과·모양 어긋남 거르기.

use snap_core::tools::HookDecl;
use snap_core::tools::HookEntry;
use snap_core::tools::hooks_from_rules;

use crate::materials::rules_text_with;

/// 표식 블록 안 선언을 읽음.
#[test]
fn reads_declarations_from_block() {
    let block =
        r#"[{ "event": "PreToolUse", "hooks": [{ "script": "1", "timeout_seconds": 5 }] }]"#;
    let read = read_from_text(&rules_text_with(block));
    let decls = hooks_from_rules(&read);
    assert_eq!(
        decls,
        vec![HookDecl {
            event: "PreToolUse".to_owned(),
            hooks: vec![HookEntry {
                script: "1".to_owned(),
                timeout_seconds: 5,
            }],
        }],
        "block declarations parse"
    );
}

/// 표식 블록이 없으면 빈 목록(훅 없이 통과).
#[test]
fn missing_block_yields_no_hooks() {
    let read = read_from_text("그냥 규칙 원문입니다");
    assert!(
        hooks_from_rules(&read).is_empty(),
        "no block means no hooks"
    );
}

/// 모양이 어긋난 선언은 건너뜀. 이벤트 이름이 없거나 훅 목록이 비면 없음.
#[test]
fn malformed_declarations_are_skipped() {
    let block = r#"[
      { "hooks": [{ "script": "1" }] },
      { "event": "PreToolUse", "hooks": [] },
      { "event": "PreToolUse", "hooks": [{ "script": "  " }] }
    ]"#;
    let read = read_from_text(&rules_text_with(block));
    assert!(
        hooks_from_rules(&read).is_empty(),
        "malformed declarations are skipped"
    );
}

/// JSON이 아니면 빈 목록.
#[test]
fn invalid_json_yields_no_hooks() {
    let read = read_from_text(&rules_text_with("[이건 JSON 아님"));
    assert!(
        hooks_from_rules(&read).is_empty(),
        "invalid json means no hooks"
    );
}

/// 읽기 결과에서 선언 목록을 뽑는 짧은 창구.
fn read_from_text(text: &str) -> snap_core::agent::ProjectRulesRead {
    snap_core::agent::ProjectRulesRead::Present {
        text: text.to_owned(),
    }
}
