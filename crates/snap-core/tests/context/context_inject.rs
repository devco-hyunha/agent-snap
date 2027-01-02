//! 다종 `@` 컨텍스트 서버 주입(`@folder`·`@rules`·`@terminal`·`@url` SSRF 차단) 시험.

use snap_core::server::session::context_inject::ContextItem;
use snap_core::server::session::context_inject::is_safe_public_url;
use snap_core::server::session::context_inject::prepend_context_items;
use tempfile::tempdir;

#[test]
fn url_ssrf_blocks_loopback_private_and_non_http() {
    assert!(!is_safe_public_url("http://127.0.0.1:8080/secret"));
    assert!(!is_safe_public_url("http://localhost/admin"));
    assert!(!is_safe_public_url("http://192.168.1.1/"));
    assert!(!is_safe_public_url("http://10.0.0.1/"));
    assert!(!is_safe_public_url("http://[::1]/"));
    assert!(!is_safe_public_url("http://[::ffff:127.0.0.1]/"));
    assert!(!is_safe_public_url("http://[::ffff:169.254.169.254]/"));
    assert!(!is_safe_public_url("file:///etc/passwd"));
    assert!(is_safe_public_url("https://example.com/docs"));
}

#[tokio::test]
async fn context_session_rejects_path_traversal() {
    let dir = tempdir().unwrap();
    let items = vec![ContextItem::Session {
        session_id: "../escape".to_owned(),
        project: None,
    }];
    let combined = prepend_context_items(dir.path(), "과제", &items).await;
    assert_eq!(combined, "과제");
}

#[tokio::test]
async fn context_items_stop_when_total_byte_budget_exceeded() {
    let dir = tempdir().unwrap();
    let chunk_a = format!("MARK_A {}", "a".repeat(31 * 1024));
    let chunk_b = format!("MARK_B {}", "b".repeat(31 * 1024));
    let chunk_c = format!("MARK_C {}", "c".repeat(31 * 1024));
    let chunk_d = format!("MARK_D {}", "d".repeat(31 * 1024));
    let chunk_e = format!("MARK_E {}", "e".repeat(31 * 1024));
    let items = vec![
        ContextItem::Terminal {
            snapshot: Some(chunk_a),
            tail_lines: None,
        },
        ContextItem::Terminal {
            snapshot: Some(chunk_b),
            tail_lines: None,
        },
        ContextItem::Terminal {
            snapshot: Some(chunk_c),
            tail_lines: None,
        },
        ContextItem::Terminal {
            snapshot: Some(chunk_d),
            tail_lines: None,
        },
        ContextItem::Terminal {
            snapshot: Some(chunk_e),
            tail_lines: None,
        },
    ];
    let combined = prepend_context_items(dir.path(), "최종 과제", &items).await;
    assert!(combined.contains("MARK_A"));
    assert!(combined.contains("MARK_D"));
    assert!(!combined.contains("MARK_E"));
    assert!(combined.ends_with("최종 과제"));
}

#[tokio::test]
async fn context_items_inject_folder_rules_and_terminal_safely() {
    let dir = tempdir().unwrap();
    std::fs::write(dir.path().join("AGENTS.md"), "규칙 본문").unwrap();
    std::fs::write(dir.path().join(".env"), "SECRET=123").unwrap();
    std::fs::write(dir.path().join("main.rs"), "fn main() {}").unwrap();

    let items = vec![
        ContextItem::Folder {
            path: ".".to_owned(),
        },
        ContextItem::Rules { path: None },
        ContextItem::Terminal {
            snapshot: Some("line1\nline2\nerror: failed".to_owned()),
            tail_lines: Some(2),
        },
    ];
    let combined = prepend_context_items(dir.path(), "작업 시작", &items).await;
    assert!(combined.contains("main.rs"));
    assert!(!combined.contains(".env"));
    assert!(combined.contains("규칙 본문"));
    assert!(combined.contains("error: failed"));
    assert!(!combined.contains("line1"));
}
