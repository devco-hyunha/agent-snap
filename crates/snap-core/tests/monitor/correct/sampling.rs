//! 샘플링 조정 전략 시험. 범주별 온도 방향과 반복 벌점, 범위 자르기를 확인.

use snap_core::config::Sampling;
use snap_core::consts::limits::TEMPERATURE_MAX;
use snap_core::consts::limits::TEMPERATURE_MIN;
use snap_core::monitor::DetectionCategory;
use snap_core::monitor::SamplingAdjustment;
use snap_core::monitor::adjust_sampling;
use snap_core::monitor::apply_sampling;
use snap_core::monitor::corrected_sampling;
use snap_core::monitor::repetition_penalty;

/// 언어 감시는 온도를 낮추는지 확인.
#[test]
fn language_categories_lower_temperature() {
    for category in [
        DetectionCategory::LanguageMix,
        DetectionCategory::LanguageDrift,
    ] {
        let lowered = apply_sampling(category, 1.0);
        assert!(
            lowered < 1.0,
            "범주 {category:?}는 온도를 낮춤(값 {lowered})"
        );
    }
}

/// 추론 반복(글자 반복)은 온도를 올리는지 확인.
#[test]
fn char_repetition_raises_temperature() {
    let raised = apply_sampling(DetectionCategory::CharRepetition, 0.5);

    assert!(raised > 0.5, "글자 반복은 온도를 올림(값 {raised})");
}

/// 범주에 조정 값이 없으면 원래 온도를 그대로 두는지 확인.
#[test]
fn categories_without_adjustment_keep_temperature() {
    for category in [
        DetectionCategory::ToolCallRepetition,
        DetectionCategory::Other,
    ] {
        assert!(
            adjust_sampling(category).is_none(),
            "범주 {category:?}는 조정 값이 없음"
        );
        assert_eq!(
            apply_sampling(category, 0.3),
            0.3,
            "범주 {category:?}의 온도는 그대로"
        );
    }
}

/// 언어 감시는 반복 벌점을 주는 반면 글자 반복은 더 강하게 주는지 확인.
#[test]
fn repetition_penalties_follow_category_direction() {
    let language = repetition_penalty(DetectionCategory::LanguageDrift, 0.0);
    let reasoning = repetition_penalty(DetectionCategory::CharRepetition, 0.0);

    assert!(language > 0.0, "언어 감시는 반복 벌점을 줌");
    assert!(
        reasoning > language,
        "글자 반복 벌점이 언어보다 큼(언어 {language}, 글자 {reasoning})"
    );
}

/// 조정 값의 온도 방향이 상수대로인지 확인.
#[test]
fn adjustment_values_match_category_direction() {
    let language = adjust_sampling(DetectionCategory::LanguageMix).expect("언어 조정 값 있음");
    let reasoning =
        adjust_sampling(DetectionCategory::CharRepetition).expect("글자 반복 조정 값 있음");

    assert!(language.temperature_factor < 1.0, "언어는 배율이 1 미만");
    assert!(
        reasoning.temperature_bonus > 0.0,
        "글자 반복은 더할 값이 0보다 큼"
    );
    assert_eq!(
        language,
        SamplingAdjustment {
            temperature_factor: language.temperature_factor,
            temperature_bonus: 0.0,
            repetition_penalty: language.repetition_penalty,
        },
        "언어 조정은 더할 값이 없음"
    );
}

/// 조정 온도가 허용 범위를 넘으면 상한·하한에서 잘리는지 확인.
#[test]
fn adjusted_temperature_is_clamped_to_allowed_range() {
    let maxed = apply_sampling(DetectionCategory::CharRepetition, TEMPERATURE_MAX);
    let lowered = apply_sampling(DetectionCategory::LanguageDrift, TEMPERATURE_MIN);

    assert!(maxed <= TEMPERATURE_MAX, "올린 온도는 상한을 넘지 않음");
    assert!(lowered >= TEMPERATURE_MIN, "낮춘 온도는 하한을 넘지 않음");
}

/// 요청 샘플링의 온도만 조정되고 다른 칸은 그대로인지 확인.
#[test]
fn corrected_sampling_keeps_other_fields() {
    let sampling = Sampling {
        temperature: Some(1.0),
        top_p: Some(0.9),
        max_tokens: Some(64),
    };

    let corrected = corrected_sampling(DetectionCategory::LanguageDrift, &sampling);

    assert!(
        corrected.temperature.expect("온도가 채워짐") < 1.0,
        "온도는 조정됨"
    );
    assert_eq!(corrected.top_p, Some(0.9), "상위 확률 합계는 그대로");
    assert_eq!(corrected.max_tokens, Some(64), "최대 토큰 수는 그대로");
}

/// 조정 값이 없는 범주는 요청 샘플링을 그대로 두는지 확인.
#[test]
fn corrected_sampling_without_adjustment_keeps_original() {
    let sampling = Sampling {
        temperature: Some(0.4),
        top_p: None,
        max_tokens: None,
    };

    let corrected = corrected_sampling(DetectionCategory::Other, &sampling);

    assert_eq!(corrected.temperature, Some(0.4), "온도 그대로");
    assert_eq!(corrected.top_p, None, "빈 칸은 그대로 없음");
}

/// 온도 칸이 없으면 온도를 조정하지 않고 그대로 두는지 확인.
/// 원래 온도를 모를 때 임의 기본 온도에서 조정하면 서버 값을 덮어 쓰게 되므로 조정하지 않음.
#[test]
fn corrected_sampling_keeps_missing_temperature_absent() {
    let sampling = Sampling {
        temperature: None,
        top_p: None,
        max_tokens: None,
    };

    let corrected = corrected_sampling(DetectionCategory::LanguageMix, &sampling);

    assert_eq!(
        corrected.temperature, None,
        "온도 칸이 없으면 조정하지 않음"
    );
}
