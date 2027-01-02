//! `<snap_state>` 결정론·점수·640B 포인터·2048B 예산 단위 시험.

use snap_core::consts::context::STATE_BLOCK_BUDGET_BYTES;
use snap_core::context::JournalKind;
use snap_core::context::JournalRow;
use snap_core::context::render_state_block;
use snap_core::context::state_block::compute_score;
use snap_core::context::state_block::decay_factor;
use snap_core::context::state_block::repeat_bonus;

#[test]
fn state_block_is_deterministic_and_within_budget() {
    let mut rows = Vec::new();
    for i in 1..=40u64 {
        rows.push(JournalRow {
            seq: i,
            turn: i as u32,
            kind: if i % 2 == 0 {
                JournalKind::Decision
            } else {
                JournalKind::Prompt
            },
            key: None,
            resolved: false,
            body: format!("항목 {i} 결정 및 작업 내용 기록"),
        });
    }
    let a = render_state_block("s1", &rows, 40);
    let b = render_state_block("s1", &rows, 40);
    assert_eq!(a, b);
    assert!(a.len() <= STATE_BLOCK_BUDGET_BYTES);
    assert!(a.starts_with("<snap_state session=\"s1\" upto=\"40\">"));
    assert!(a.ends_with("</snap_state>"));
}

#[test]
fn state_block_replaces_over_640b_with_pointer_without_truncation() {
    let long_body = "x".repeat(700);
    let rows = vec![JournalRow {
        seq: 7,
        turn: 1,
        kind: JournalKind::Decision,
        key: None,
        resolved: false,
        body: long_body.clone(),
    }];
    let rendered = render_state_block("s2", &rows, 1);
    assert!(rendered.contains("#7 (700B) ctx_resume(seq:7)"));
    assert!(!rendered.contains(&long_body));
}

#[test]
fn state_block_scoring_decay_and_resolved_errors() {
    assert!((decay_factor(0) - 1.0).abs() < 1e-9);
    assert!((decay_factor(4) - 0.625).abs() < 1e-9);
    assert_eq!(repeat_bonus(1), 1);
    assert_eq!(repeat_bonus(4), 3);
    assert!(compute_score(JournalKind::ToolError, 0, 1) > compute_score(JournalKind::Index, 0, 1));

    let rows = vec![
        JournalRow {
            seq: 1,
            turn: 1,
            kind: JournalKind::ToolError,
            key: Some("build".to_owned()),
            resolved: false,
            body: "compile error".to_owned(),
        },
        JournalRow {
            seq: 2,
            turn: 2,
            kind: JournalKind::ToolError,
            key: Some("build".to_owned()),
            resolved: true,
            body: "fixed".to_owned(),
        },
    ];
    let rendered = render_state_block("s3", &rows, 2);
    assert!(!rendered.contains("compile error"));
}
