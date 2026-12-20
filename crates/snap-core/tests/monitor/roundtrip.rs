//! 감지 결과 타입의 직렬화·역직렬화 왕복 확인.

use snap_core::monitor::DetectionCategory;
use snap_core::monitor::DetectionHit;
use snap_core::monitor::DetectionSignal;
use snap_core::monitor::RULE_LANGUAGE_DRIFT_RATIO;
use snap_core::monitor::RULE_LANGUAGE_MIX_FOREIGN_SCRIPT;
use snap_core::monitor::RULE_REPEATED_SPAN;
use snap_core::monitor::RULE_TOOL_CALL_REPEATED;

/// 범주 5종과 신호 종류별 값이 직렬화 후 그대로 되돌아옴.
#[test]
fn hit_round_trips_through_json() {
    let hits = vec![
        DetectionHit {
            category: DetectionCategory::LanguageMix,
            signal: DetectionSignal::ForeignScript {
                start: 3,
                end: 8,
                text: "漢字だ".to_string(),
            },
            evidence: "표제어 漢字だ 마다".to_string(),
            rule: RULE_LANGUAGE_MIX_FOREIGN_SCRIPT.to_owned(),
            measured: None,
        },
        DetectionHit {
            category: DetectionCategory::LanguageDrift,
            signal: DetectionSignal::ScriptRatio {
                measured: 120,
                outside: 41,
            },
            evidence: "foreign sentence without hangul here".to_string(),
            rule: RULE_LANGUAGE_DRIFT_RATIO.to_owned(),
            measured: Some("41/120".to_string()),
        },
        DetectionHit {
            category: DetectionCategory::CharRepetition,
            signal: DetectionSignal::RepeatedSpan {
                start: 10,
                end: 40,
                unit: "は".to_string(),
                count: 15,
            },
            evidence: "文にははははは가 반복된다".to_string(),
            rule: RULE_REPEATED_SPAN.to_owned(),
            measured: None,
        },
        DetectionHit {
            category: DetectionCategory::ToolCallRepetition,
            signal: DetectionSignal::ToolCall {
                name: "read_file".to_string(),
                arguments: "{\"path\":\"a.txt\"}".to_string(),
                repeats: 3,
                streak_step: 5,
            },
            evidence: "{\"path\":\"a.txt\"}".to_string(),
            rule: RULE_TOOL_CALL_REPEATED.to_owned(),
            measured: None,
        },
        DetectionHit {
            category: DetectionCategory::Other,
            signal: DetectionSignal::Free("특수 신호".to_string()),
            evidence: String::new(),
            rule: String::new(),
            measured: None,
        },
    ];

    for hit in &hits {
        let text = serde_json::to_string(hit).expect("test serializes hit");
        let back: DetectionHit = serde_json::from_str(&text).expect("test deserializes hit");
        assert_eq!(back, *hit, "왕복 후 값이 그대로 있음: {text}");
    }
}
