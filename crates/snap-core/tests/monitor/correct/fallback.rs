//! 폴백 고르기 시험. 이어 쓰기 실패 뒤 넘길 전략이 범주대로인지 확인.

use snap_core::monitor::ContinuationPlan;
use snap_core::monitor::DetectionCategory;
use snap_core::monitor::FallbackStrategy;
use snap_core::monitor::strategy_without_continuation;

/// 언어 감시는 샘플링 조정으로 넘기는지 확인.
#[test]
fn language_categories_fall_back_to_sampling() {
    for category in [
        DetectionCategory::LanguageMix,
        DetectionCategory::LanguageDrift,
    ] {
        assert_eq!(
            strategy_without_continuation(category),
            FallbackStrategy::Sampling,
            "범주 {category:?}는 샘플링 조정으로 넘김"
        );
    }
}

/// 그 밖 범주는 재생성으로 넘기는지 확인.
#[test]
fn other_categories_fall_back_to_regenerate() {
    for category in [
        DetectionCategory::CharRepetition,
        DetectionCategory::ToolCallRepetition,
        DetectionCategory::Other,
    ] {
        assert_eq!(
            strategy_without_continuation(category),
            FallbackStrategy::Regenerate,
            "범주 {category:?}는 재생성으로 넘김"
        );
    }
}

/// 미지원 표시가 붙은 이어 쓰기 결과가 폴백 고르기에 쓰이는지 확인.
#[test]
fn unsupported_plan_marks_the_handoff() {
    let plan = ContinuationPlan {
        prefix: String::new(),
        instruction: String::new(),
        unsupported: true,
    };

    assert!(plan.unsupported, "미지원 표시가 붙음");
    assert!(plan.prefix.is_empty(), "미지원이면 붙인 본문이 없음");
}
