//! 임계치 설정 검증·정규화 시험. 90 초과 퍼센트는 거부하지 않고 90으로 클램프(결정 79).

use std::path::Path;

use snap_core::config::config_from_str;

const PATH: &str = "dir/snap.jsonc";

/// 설정 텍스트 읽기.
fn parse(text: &str) -> Result<snap_core::config::Config, snap_core::config::ConfigError> {
    config_from_str(text, Path::new(PATH))
}

/// `context` 칸을 담은 설정 텍스트.
fn config_with(context: &str) -> String {
    format!(r#"{{ "context": {context} }}"#)
}

#[test]
fn a_percent_over_ninety_is_clamped_to_ninety() {
    // 결정 79: 90을 넘는 값은 거부하지 않고 90으로 강제.
    let config = parse(&config_with(r#"{ "compact_percent": 95 }"#))
        .expect("a percent over the cap is clamped, not rejected");

    assert_eq!(
        config.context.compact_percent, 90,
        "the value is forced to the cap"
    );
}

#[test]
fn the_default_percent_and_tokens_come_from_constants() {
    // 기본값은 상수 정본(제품 임계 수치 임의 변경 금지).
    let config = parse("{}").expect("an empty config uses defaults");

    assert_eq!(
        config.context.compact_percent,
        snap_core::consts::threshold::DEFAULT_COMPACT_THRESHOLD_PERCENT
    );
    assert_eq!(
        config.context.compact_tokens,
        snap_core::consts::threshold::DEFAULT_COMPACT_THRESHOLD_TOKENS
    );
}

#[test]
fn a_percent_within_range_is_kept() {
    // 범위 안 값은 그대로 유지.
    let config =
        parse(&config_with(r#"{ "compact_percent": 70 }"#)).expect("a value in range is accepted");

    assert_eq!(config.context.compact_percent, 70, "the value is kept");
}

#[test]
fn the_cap_boundary_is_kept() {
    // 상한 자체(90)는 그대로.
    let config =
        parse(&config_with(r#"{ "compact_percent": 90 }"#)).expect("the cap itself is accepted");

    assert_eq!(config.context.compact_percent, 90, "the cap stays ninety");
}

#[test]
fn the_token_threshold_is_kept_as_is() {
    // 토큰 기준은 클램프 대상이 아님.
    let config =
        parse(&config_with(r#"{ "compact_tokens": 20000 }"#)).expect("the token value is accepted");

    assert_eq!(config.context.compact_tokens, 20_000);
}

#[test]
fn both_values_reach_the_limit_together() {
    // 읽기+클램프+한계 계산만 확인(실행 창구 연결은 threshold_mock 정본).
    // 두 값이 함께 설정돼 있으면 토큰 한도가 더 이른 값으로 계산됨을 확인.
    let config = parse(&config_with(
        r#"{ "compact_percent": 95, "compact_tokens": 300 }"#,
    ))
    .expect("both values are read");

    let threshold = snap_core::agent::chat::CompactThreshold {
        percent: config.context.compact_percent,
        tokens: config.context.compact_tokens,
    };

    assert_eq!(threshold.percent, 90, "the percent was clamped");
    assert_eq!(threshold.tokens, 300, "the token value is untouched");
    assert_eq!(
        snap_core::agent::chat::effective_limit_of(1000, &threshold),
        300,
        "the token limit is the earlier value"
    );
}
