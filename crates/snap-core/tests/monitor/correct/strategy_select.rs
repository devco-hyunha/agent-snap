//! 전략 이름→전략 고르기(`strategy_of_name`)와 범주별 선택(`category_strategy`)의 책임용 시험.

use snap_core::config::MonitorStrategySettings;
use snap_core::monitor::CorrectionStrategy;
use snap_core::monitor::DetectionCategory;
use snap_core::monitor::category_strategy;
use snap_core::monitor::strategy_of_name;

/// 전략 이름 4종이 모두 목록 안에 있는지 확인.
#[test]
fn strategy_of_name_accepts_all_four_names() {
    for name in [
        "continuation",
        "regenerate",
        "sampling",
        "repetition_critique",
    ] {
        assert!(
            strategy_of_name(name).is_some(),
            "전략 이름 {name}이 목록 안에 있음"
        );
    }
}

/// 목록 밖 전략 이름은 거부되는지 확인.
#[test]
fn strategy_of_name_rejects_unknown_names() {
    for name in ["", "unknown", "CONTINUATION", "Continuation", "regen"] {
        assert!(
            strategy_of_name(name).is_none(),
            "목록 밖 전략 이름 {name:?}은 거부됨"
        );
    }
}

/// 범주별 전략 선택: 설정 값이 있으면 그 값, 없으면 기본 전략.
#[test]
fn category_strategy_uses_settings_when_present() {
    let settings = MonitorStrategySettings {
        language_mix: "sampling".to_owned(),
        language_drift: "regenerate".to_owned(),
        repetition: "continuation".to_owned(),
        tool_repeat: "repetition_critique".to_owned(),
    };

    assert_eq!(
        category_strategy(DetectionCategory::LanguageMix, &settings),
        CorrectionStrategy::Sampling,
        "언어 혼합: 설정 값(sampling)이 선택됨"
    );
    assert_eq!(
        category_strategy(DetectionCategory::CharRepetition, &settings),
        CorrectionStrategy::Continuation,
        "글자 반복: 설정 값(continuation)이 선택됨"
    );
}
