//! 프로덕션 배선 조합 시험. `chunk_monitor_set`·`step_monitor_set`이 감시체들을 이어 붙이고
//! 첫 감지에서 멈춤을 확인. 규칙별 켜기는 기본 켜짐 값으로 넣고, 꺼짐 분기는 별도 시험에서 확인.

use snap_core::config::MonitorRuleSettings;
use snap_core::consts::monitor::TOOL_REPEAT_MIN_COUNT;
use snap_core::monitor::CompositeMonitor;
use snap_core::monitor::Detection;
use snap_core::monitor::DetectionCategory;
use snap_core::monitor::Monitor;
use snap_core::monitor::chunk_monitor_set;
use snap_core::monitor::step_monitor_set;

use crate::materials::chunk;

/// 기본 켜짐 규칙 값. 프로덕션 기본과 같은 조합을 보는 재료.
fn all_rules_on() -> MonitorRuleSettings {
    MonitorRuleSettings::default()
}

/// 청크 조합이 언어 혼합 감지 결과로 이어 붙는지 확인.
#[test]
fn chunk_set_detects_foreign_script() {
    let mut monitor = chunk_monitor_set(&all_rules_on());

    let detected = monitor.on_chunk(&chunk("감사합니다 漢字로 씁니다"));

    match detected {
        Detection::Found(hit) => {
            assert_eq!(
                hit.category,
                DetectionCategory::LanguageMix,
                "범주는 언어 혼합"
            );
        }
        other => panic!("expected detection, got {other:?}"),
    }
}

/// 청크 조합이 깨끗한 본문은 감지 없음으로 두는지 확인.
#[test]
fn chunk_set_keeps_clean_text_undetected() {
    let mut monitor = chunk_monitor_set(&all_rules_on());

    assert_eq!(
        monitor.on_chunk(&chunk("깨끗한 한글 문장입니다.")),
        Detection::None,
        "깨끗한 본문은 감지 없음"
    );
}

/// 스텝 조합이 같은 도구 호출 반복을 감지하는지 확인.
#[test]
fn step_set_detects_repeated_tool_call() {
    let mut monitor = step_monitor_set(&all_rules_on());
    let value = serde_json::json!({"path": "a.txt"});

    for index in 0..TOOL_REPEAT_MIN_COUNT - 1 {
        assert_eq!(
            monitor.on_step("read_file", &value),
            Detection::None,
            "임계값 전 스텝 {index}는 감지 없음"
        );
    }

    let detected = monitor.on_step("read_file", &value);
    match detected {
        Detection::Found(hit) => {
            assert_eq!(
                hit.category,
                DetectionCategory::ToolCallRepetition,
                "범주는 도구 호출 반복"
            );
        }
        other => panic!("expected detection, got {other:?}"),
    }
}

/// 빈 합성체는 어떤 입력에도 감지 없음인지 확인.
#[test]
fn empty_composite_never_detects() {
    let mut monitor = CompositeMonitor::new();

    assert_eq!(
        monitor.on_chunk(&chunk("한자 漢字")),
        Detection::None,
        "빈 합성체는 청크 감지 없음"
    );
    assert_eq!(
        monitor.on_step("read_file", &serde_json::json!({"path": "a.txt"})),
        Detection::None,
        "빈 합성체는 스텝 감지 없음"
    );
}
