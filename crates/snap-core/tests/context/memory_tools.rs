//! 메모리 쓰기·삭제 도구(승인·비밀 차단·중복 경고) 및 최상위 지시 배치 단위 시험.

use serde_json::json;
use snap_core::agent::memory::paths::index_file_in;
use snap_core::agent::memory::paths::memory_dir_for_project;
use snap_core::agent::system_text_with_direct;
use snap_core::config::Config;
use snap_core::run::RejectAll;
use snap_core::tools::BackgroundList;
use snap_core::tools::MemoryDelete;
use snap_core::tools::MemoryWrite;
use snap_core::tools::Tool;
use snap_core::tools::ToolContext;
use snap_core::tools::ToolOutcome;
use tempfile::tempdir;
use tokio_util::sync::CancellationToken;

#[tokio::test]
async fn memory_write_rejects_secrets_and_updates_project_index() {
    let config_home = tempdir().unwrap();
    let project_dir = tempdir().unwrap();
    std::fs::write(
        project_dir.path().join("AGENTS.md"),
        "빌드는 반드시 release 모드로 실행합니다.\n",
    )
    .unwrap();
    let config: Config = serde_json::from_str(r#"{"endpoints":[]}"#).unwrap();
    let bg = BackgroundList::new();
    let ctx = ToolContext::new(
        project_dir.path(),
        config_home.path(),
        &config,
        &RejectAll,
        CancellationToken::new(),
        &bg,
    );

    assert!(MemoryWrite.executes_writes());
    assert!(MemoryDelete.executes_writes());

    let blocked = MemoryWrite
        .execute(
            &ctx,
            &json!({
                "name": "secret.md",
                "summary": "키 메모",
                "content": "api_key = sk-1234567890abcdef123456"
            }),
        )
        .await;
    assert!(matches!(blocked, ToolOutcome::Failure { .. }));

    let ok = MemoryWrite
        .execute(
            &ctx,
            &json!({
                "name": "build.md",
                "summary": "빌드는 반드시 release 모드로 실행합니다.",
                "content": "cargo build --release"
            }),
        )
        .await;
    match ok {
        ToolOutcome::Success { content } => assert!(content.contains("중복")),
        other => panic!("expected Success, got {other:?}"),
    }

    let mem_dir = memory_dir_for_project(config_home.path(), project_dir.path());
    assert!(mem_dir.join("build.md").is_file());
    let idx = std::fs::read_to_string(index_file_in(&mem_dir)).unwrap();
    assert!(idx.contains("build.md"));

    let del = MemoryDelete
        .execute(&ctx, &json!({ "name": "build.md" }))
        .await;
    assert!(matches!(del, ToolOutcome::Success { .. }));
    assert!(!mem_dir.join("build.md").is_file());
}

#[test]
fn user_direct_instructions_precede_file_based_rules() {
    let prompt = system_text_with_direct(
        "기본 규범",
        Some("사용자 최상위 지시"),
        Some("AGENTS.md 파일 규칙"),
    );
    let direct_pos = prompt.find("사용자 최상위 지시").unwrap();
    let file_pos = prompt.find("AGENTS.md 파일 규칙").unwrap();
    assert!(direct_pos < file_pos);
}
