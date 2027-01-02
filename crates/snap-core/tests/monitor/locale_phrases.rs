//! 감시 문구 상수 확인 시험. 범주별 키 자리와 양쪽 언어 키 개수 일치를 확인.

/// 감지 범주 4종(`DetectionCategory`)마다 선택 언어 문구 자리가 하나씩 있음 확인.
#[test]
fn every_detection_category_has_a_phrase() {
    assert!(
        !snap_core::locale::monitor::MONITOR_DETECT_LANGUAGE_MIX.is_empty(),
        "language mix text is not empty"
    );
    assert!(
        !snap_core::locale::monitor::MONITOR_DETECT_LANGUAGE_DRIFT.is_empty(),
        "language drift text is not empty"
    );
    assert!(
        !snap_core::locale::monitor::MONITOR_DETECT_CHAR_REPETITION.is_empty(),
        "char repetition text is not empty"
    );
    assert!(
        !snap_core::locale::monitor::MONITOR_DETECT_TOOL_REPEAT.is_empty(),
        "tool repeat text is not empty"
    );
}

/// 한국어·영어에 같은 개수의 키가 있고 빈 문구가 없음 확인.
#[test]
fn both_languages_have_the_same_key_count() {
    let korean = korean_keys();
    let english = english_keys();
    assert_eq!(korean.len(), english.len(), "key counts match");
    for (ko, en) in korean.iter().zip(english.iter()) {
        assert!(!ko.is_empty(), "korean text is not empty");
        assert!(!en.is_empty(), "english text is not empty");
        assert_ne!(ko, en, "languages are different texts");
    }
}

/// 선택 언어(재수출) 문구 키 4종 목록.
fn korean_keys() -> [&'static str; 4] {
    [
        snap_core::locale::monitor::MONITOR_DETECT_LANGUAGE_MIX.as_str(),
        snap_core::locale::monitor::MONITOR_DETECT_LANGUAGE_DRIFT.as_str(),
        snap_core::locale::monitor::MONITOR_DETECT_CHAR_REPETITION.as_str(),
        snap_core::locale::monitor::MONITOR_DETECT_TOOL_REPEAT.as_str(),
    ]
}

/// 영어 문구 키 4종 목록.
fn english_keys() -> [&'static str; 4] {
    [
        snap_core::locale::en::monitor::MONITOR_DETECT_LANGUAGE_MIX,
        snap_core::locale::en::monitor::MONITOR_DETECT_LANGUAGE_DRIFT,
        snap_core::locale::en::monitor::MONITOR_DETECT_CHAR_REPETITION,
        snap_core::locale::en::monitor::MONITOR_DETECT_TOOL_REPEAT,
    ]
}
