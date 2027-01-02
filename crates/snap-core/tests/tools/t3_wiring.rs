//! `read_file` 이미지 판별·`ask_user` 대화형 질의·`execute` 쓰기 도구 개방 시험.

use std::sync::Arc;
use std::time::Duration;

use serde_json::json;
use snap_core::config::Config;
use snap_core::consts::read::IMAGE_MAX_BYTES;
use snap_core::locale::file::FILE_IMAGE_OVER_LIMIT;
use snap_core::server::approval::ApprovalBoard;
use snap_core::server::approval::ServerApprover;
use snap_core::server::session::InterruptBoard;
use snap_core::tools::Approval;
use snap_core::tools::AskUser;
use snap_core::tools::BackgroundList;
use snap_core::tools::ReadFile;
use snap_core::tools::Tool;
use snap_core::tools::ToolContext;
use snap_core::tools::ToolOutcome;
use tokio_util::sync::CancellationToken;

use crate::static_approver::StaticApprover;

#[tokio::test]
async fn read_file_returns_multimodal_block_for_png_and_notice_over_limit() {
    let dir = tempfile::tempdir().expect("tempdir");
    let small = dir.path().join("ok.png");
    let mut png = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    png.extend_from_slice(&[1, 2, 3, 4]);
    std::fs::write(&small, &png).expect("write small png");

    let large = dir.path().join("big.png");
    let mut big = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    big.resize(IMAGE_MAX_BYTES + 16, 0);
    std::fs::write(&large, &big).expect("write big png");

    let config: Config = serde_json::from_str("{}").expect("config");
    let approver = StaticApprover::new(Approval::Rejected);
    let bg = BackgroundList::new();
    let ctx = ToolContext::new(
        dir.path(),
        dir.path(),
        &config,
        &approver,
        CancellationToken::new(),
        &bg,
    );

    let ok_out = ReadFile.execute(&ctx, &json!({ "path": "ok.png" })).await;
    match ok_out {
        ToolOutcome::Success { content } => {
            assert!(content.contains("\"type\":\"image_url\""));
            assert!(content.contains("data:image/png;base64,"));
        }
        other => panic!("expected image block success, got {other:?}"),
    }

    let big_out = ReadFile.execute(&ctx, &json!({ "path": "big.png" })).await;
    match big_out {
        ToolOutcome::Success { content } => {
            assert!(content.contains(FILE_IMAGE_OVER_LIMIT.as_str()));
        }
        other => panic!("expected over-limit notice, got {other:?}"),
    }
}

#[tokio::test]
async fn ask_user_waits_for_server_approval_note_reply() {
    let dir = tempfile::tempdir().expect("tempdir");
    let config: Config = serde_json::from_str("{}").expect("config");
    let board = Arc::new(ApprovalBoard::new());
    let interrupts = Arc::new(InterruptBoard::new());
    let server_approver = ServerApprover::new(
        Arc::clone(&board),
        Duration::from_secs(5),
        Arc::clone(&interrupts),
        "s-ask".to_owned(),
    );
    let sync_approver = StaticApprover::new(Approval::Rejected);
    let bg = BackgroundList::new();
    let ctx = ToolContext::with_async_approver(
        dir.path(),
        dir.path(),
        &config,
        &sync_approver,
        &server_approver,
        CancellationToken::new(),
        &bg,
    );

    let board_reply = Arc::clone(&board);
    let replier = tokio::spawn(async move {
        for _ in 0..50 {
            if let Some(key) = board_reply.first_pending_of("s-ask") {
                let _ = board_reply.decide_with_note(
                    &key,
                    Approval::Approved,
                    Some("B안으로 진행".to_owned()),
                );
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    });

    let outcome = AskUser
        .execute(&ctx, &json!({ "question": "A안과 B안 중 선택하세요" }))
        .await;
    replier.await.expect("replier");

    assert_eq!(
        outcome,
        ToolOutcome::Success {
            content: "B안으로 진행".to_owned(),
        }
    );
}
