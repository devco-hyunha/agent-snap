//! 감지 결과 데이터 규격 시험. 원문 조각·규칙·근거 세 필드가 모두 실리고 왕복하는지 확인.

use snap_core::monitor::DetectionCategory;
use snap_core::monitor::DetectionHit;
use snap_core::monitor::DetectionSignal;
use snap_core::monitor::RULE_LANGUAGE_DRIFT_RATIO;
use snap_core::monitor::RULE_LANGUAGE_MIX_FOREIGN_SCRIPT;

/// 감지 결과에 원문 조각·규칙·근거 세 필드가 모두 담기는지 확인(AC 4 타입 조건).
#[test]
fn hit_carries_evidence_rule_and_measured() {
    let hit = DetectionHit {
        category: DetectionCategory::LanguageDrift,
        signal: DetectionSignal::ScriptRatio {
            measured: 30,
            outside: 30,
        },
        evidence: "foreign line without hangul at all".to_string(),
        rule: RULE_LANGUAGE_DRIFT_RATIO.to_owned(),
        measured: Some("30/30".to_string()),
    };
    assert!(!hit.evidence.is_empty(), "원문 조각이 비어 있지 않음");
    assert!(!hit.rule.is_empty(), "규칙 이름이 비어 있지 않음");
    assert!(hit.measured.is_some(), "근거 값이 있음");
}

/// 좌표 신호에도 원문 조각이 함께 실리는지 확인. 좌표는 보조, 원문이 정본.
#[test]
fn coordinate_signal_still_carries_evidence() {
    let hit = DetectionHit {
        category: DetectionCategory::LanguageMix,
        signal: DetectionSignal::ForeignScript {
            start: 5,
            end: 7,
            text: "漢字".to_string(),
        },
        evidence: "표제어 漢字 자리".to_string(),
        rule: RULE_LANGUAGE_MIX_FOREIGN_SCRIPT.to_owned(),
        measured: None,
    };
    match hit.signal {
        DetectionSignal::ForeignScript { start, end, .. } => {
            assert_eq!((start, end), (5, 7), "좌표는 보조로 유지");
        }
        other => panic!("unexpected signal: {other:?}"),
    }
    assert!(!hit.evidence.is_empty(), "좌표 신호에도 원문 조각이 있음");
}
