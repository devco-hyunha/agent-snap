//! 계층 조립 상한 시험. 빈 층 걸러내기·상한 초과 길이 표시만 확인.

use snap_core::agent::LayerRead;
use snap_core::agent::LayeredRules;
use snap_core::agent::assemble_rules;
use snap_core::agent::over_limit_notice;
use snap_core::consts::agent::PROJECT_RULES_MAX_BYTES;

/// 빈 원문 층과 파일 없음 층이 조립에 아무것도 더하지 않는지 확인.
#[test]
fn empty_and_missing_layers_add_nothing() {
    let layers = LayeredRules::new(vec![
        LayerRead::Present {
            text: "   ".to_owned(),
        },
        LayerRead::Missing,
        LayerRead::Failed,
        LayerRead::Present {
            text: "지시 한 줄".to_owned(),
        },
    ]);

    let got = assemble_rules(&layers);

    assert_eq!(
        got.as_deref(),
        Some("지시 한 줄"),
        "empty, missing, and failed layers add no text"
    );
}

/// 계층 전체에 원문이 없으면 조립 결과도 없는지 확인.
#[test]
fn all_empty_layers_carry_no_text() {
    let layers = LayeredRules::new(vec![LayerRead::Missing, LayerRead::Missing]);

    assert!(
        assemble_rules(&layers).is_none(),
        "layers without any original text carry no rules text"
    );
}

/// 계층 전체 합본이 상한을 넘으면 길이 표시가 나오는지 확인.
#[test]
fn over_limit_notice_shows_total_length() {
    let long = "a".repeat(PROJECT_RULES_MAX_BYTES);
    let layers = LayeredRules::new(vec![
        LayerRead::Present { text: long },
        LayerRead::Present {
            text: "조상 지시".to_owned(),
        },
    ]);

    let notice = over_limit_notice(&layers).expect("over-limit assembly carries a notice");

    let assembled = assemble_rules(&layers).unwrap_or_default();
    assert!(
        notice.contains(&assembled.len().to_string()),
        "notice carries the assembled byte length: {notice}"
    );
}

/// 상한 이하 합본에는 표시가 없는지 확인.
#[test]
fn under_limit_assembly_carries_no_notice() {
    let layers = LayeredRules::new(vec![LayerRead::Present {
        text: "지시 한 줄".to_owned(),
    }]);

    assert!(
        over_limit_notice(&layers).is_none(),
        "under-limit assembly carries no over-limit notice"
    );
}
