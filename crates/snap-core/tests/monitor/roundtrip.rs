//! 감지 결과 타입의 직렬화·역직렬화 왕복 확인.

use snap_core::monitor::DetectionCategory;
use snap_core::monitor::DetectionHit;
use snap_core::monitor::DetectionSignal;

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
        },
        DetectionHit {
            category: DetectionCategory::LanguageDrift,
            signal: DetectionSignal::ScriptRatio {
                measured: 120,
                outside: 41,
            },
        },
        DetectionHit {
            category: DetectionCategory::CharRepetition,
            signal: DetectionSignal::RepeatedSpan {
                start: 10,
                end: 40,
                unit: "は".to_string(),
                count: 15,
            },
        },
        DetectionHit {
            category: DetectionCategory::ToolCallRepetition,
            signal: DetectionSignal::ToolCall {
                name: "read_file".to_string(),
                arguments: "{\"path\":\"a.txt\"}".to_string(),
                repeats: 3,
            },
        },
        DetectionHit {
            category: DetectionCategory::Other,
            signal: DetectionSignal::Free("특수 신호".to_string()),
        },
    ];

    for hit in &hits {
        let text = serde_json::to_string(hit).expect("test serializes hit");
        let back: DetectionHit = serde_json::from_str(&text).expect("test deserializes hit");
        assert_eq!(back, *hit, "왕복 후 값이 그대로 있음: {text}");
    }
}
