//! 이전 턴 이력 자동 압축 공용 헬퍼 단위 시험.

use snap_core::agent::chat::compact::validate_summary;
use snap_core::agent::chat::compact_prior_turns;
use snap_core::config::config_from_str;
use snap_core::session::estimate_prompt_tokens;
use std::path::Path;

/// 시험용 기본 설정.
#[allow(clippy::expect_used)]
fn test_config() -> snap_core::config::Config {
    config_from_str(
        r#"{ "context": { "compact_percent": 80, "compact_tokens": 50000 } }"#,
        Path::new("test.jsonc"),
    )
    .expect("config parses")
}

#[test]
fn empty_history_returns_untouched() {
    let config = test_config();
    let (turns, notices) = compact_prior_turns(Vec::new(), &config, 200, None);
    assert!(turns.is_empty());
    assert!(notices.is_empty());
}

#[test]
fn under_threshold_history_is_not_modified() {
    let config = test_config();
    let original = vec![("안녕".to_owned(), "반갑습니다".to_owned())];
    let (turns, notices) = compact_prior_turns(original.clone(), &config, 4096, None);
    assert_eq!(turns, original);
    assert!(notices.is_empty());
}

#[test]
fn over_threshold_history_is_compacted_within_window() {
    let config = test_config();
    let long_a = "가나다라마바사아자차".repeat(60);
    let long_b = "비밀 없이 진행 반드시 확인".repeat(60);
    let original = vec![
        ("첫 목표".to_owned(), long_a.clone()),
        ("금지 조건 유지".to_owned(), long_b),
        ("마지막 질문".to_owned(), "짧은 답".to_owned()),
    ];
    let window = 300;
    let (turns, notices) = compact_prior_turns(original, &config, window, None);
    let texts: Vec<&str> = turns
        .iter()
        .flat_map(|(i, o)| [i.as_str(), o.as_str()])
        .collect();
    assert!(!notices.is_empty(), "compaction emits notices");
    assert!(
        estimate_prompt_tokens(&texts) <= window,
        "compacted history stays within context_window"
    );
    assert!(
        turns.iter().any(|(_, o)| validate_summary(o).is_ok()),
        "compacted history carries a valid structured summary"
    );
}

#[test]
fn template_summary_redacts_secrets() {
    let record = snap_core::agent::chat::record_from_turns(&[(
        "토큰 sk-1234567890abcdefghijklmnop 사용".to_owned(),
        "완료".to_owned(),
    )]);
    let summary = snap_core::agent::chat::template_summary_of(record.messages(), 400);
    assert!(validate_summary(&summary).is_ok());
    assert!(!summary.contains("sk-1234567890abcdefghijklmnop"));
}
