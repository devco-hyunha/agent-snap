//! 미리 압축 판정 시험(결정 79). 창을 넘기 전에 더 이른 값(OR)에서 압축 시작을 정함 확인.

use snap_core::agent::RecordedMessage;
use snap_core::agent::Role;
use snap_core::agent::chat::CompactThreshold;
use snap_core::agent::chat::effective_limit_of;
use snap_core::agent::chat::threshold_reached;
use snap_core::agent::chat::window_percent_limit;

/// 글자 수로 토큰 수를 정하는 재료(4글자당 1토큰 어림 정본 재사용).
fn conversation(body_chars: usize) -> Vec<RecordedMessage> {
    vec![RecordedMessage::new(
        Role::User,
        &"가".repeat(body_chars),
        &[],
    )]
}

/// 판정 기준 묶음.
fn threshold(percent: u64, tokens: u64) -> CompactThreshold {
    CompactThreshold { percent, tokens }
}

#[test]
fn compaction_starts_before_the_window_is_full() {
    // 결정 79 목적: 창(1000)을 다 채우기 전에 임계 퍼센트(50%=500)에서 미리 압축.
    let messages = conversation(520 * 4); // 520토큰
    let verdict = threshold_reached(&messages, 1000, &threshold(50, 1_000_000));

    assert!(
        verdict.needed,
        "half-full window already triggers compaction"
    );
    assert_eq!(verdict.tokens, 520, "token estimate is reported");
    assert_eq!(
        verdict.effective_limit, 500,
        "percent limit is the earlier value"
    );
}

#[test]
fn nothing_triggers_below_the_earlier_value() {
    // 임계 아래에서는 압축하지 않음.
    let messages = conversation(100 * 4); // 100토큰
    let verdict = threshold_reached(&messages, 1000, &threshold(50, 1_000_000));

    assert!(!verdict.needed, "below the threshold no compaction");
    assert_eq!(verdict.effective_limit, 500);
}

#[test]
fn token_threshold_triggers_even_when_percent_is_far() {
    // 토큰 기준이 더 이르면 그쪽이 탔음을 확인.
    let messages = conversation(300 * 4); // 300토큰
    let verdict = threshold_reached(&messages, 100_000, &threshold(90, 200));

    assert!(verdict.needed, "the token limit is the earlier trigger");
    assert_eq!(
        verdict.effective_limit, 200,
        "the token value wins as earlier"
    );
}

#[test]
fn either_limit_reaching_triggers_compaction() {
    // OR 기준: 어느 하나만 닿아도 압축 대상.
    let messages = conversation(500 * 4); // 500토큰
    let by_percent = threshold_reached(&messages, 1000, &threshold(50, 1_000_000));
    let by_tokens = threshold_reached(&messages, 100_000, &threshold(90, 500));

    assert!(by_percent.needed, "the percent limit alone triggers");
    assert!(by_tokens.needed, "the token limit alone triggers");
}

#[test]
fn the_earlier_value_wins_as_the_effective_limit() {
    // 두 값이 함께 있으면 더 이른(작은) 값이 기준.
    let cases = [
        (threshold(10, 1_000), 100, "percent is earlier"),
        (threshold(90, 50), 1_000, "tokens are earlier"),
        (
            threshold(50, 500),
            1_000,
            "equal values still count as reached",
        ),
    ];
    for (config, window, note) in cases {
        let limit = effective_limit_of(window, &config);
        let expected = window_percent_limit(window, config.percent).min(config.tokens);
        assert_eq!(limit, expected, "{note}");
    }
}

#[test]
fn the_effective_limit_never_falls_below_one() {
    // 창이 아주 작아도 기준은 최소 1(0으로 나뉘지 않음).
    let limit = effective_limit_of(1, &threshold(1, 1));
    assert_eq!(limit, 1, "the limit stays at least one token");
}
