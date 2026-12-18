//! 이어 쓰기 전략 시험. 잘린 자리·교정 지시·서버 미지원 감지를 확인.

use snap_core::llm::ChunkDelta;
use snap_core::llm::FieldText;
use snap_core::locale::monitor::CORRECTION_INSTRUCTION_CONTINUATION;
use snap_core::monitor::Detection;
use snap_core::monitor::DetectionSignal;
use snap_core::monitor::LanguageMixedMonitor;
use snap_core::monitor::Monitor;
use snap_core::monitor::continuation_plan;

/// 문제 표식이 든 언어 혼합 신호.
fn foreign_signal(text: &str) -> DetectionSignal {
    DetectionSignal::ForeignScript {
        start: 0,
        end: text.chars().count(),
        text: text.to_owned(),
    }
}

/// 서버가 이어 쓰기를 지원할 때 깨끗한 지점까지 자르고 교정 지시를 붙이는지 확인.
#[test]
fn supported_server_cuts_prefix_and_attaches_instruction() {
    let evidence = "안녕하세요. 감사합니다 漢字로 이어 씁니다";
    let plan = continuation_plan(evidence, &foreign_signal("漢字"), true);

    assert!(
        !plan.unsupported,
        "지원하는 서버는 미지원으로 표시하지 않음"
    );
    assert_eq!(
        plan.prefix, "안녕하세요.",
        "문제 구간 앞 문장 끝(마침표)까지만 남김"
    );
    assert_eq!(
        plan.instruction, CORRECTION_INSTRUCTION_CONTINUATION,
        "교정 지시는 locale 문구를 씀"
    );
}

/// 문장 끝을 못 찾으면 잘린 자료가 빈 값이 되는지 확인.
#[test]
fn no_sentence_end_leaves_empty_prefix() {
    let evidence = "한자 漢字가 섞인 문장입니다";
    let plan = continuation_plan(evidence, &foreign_signal("漢字"), true);

    assert_eq!(plan.prefix, "", "문장 끝이 없으면 자른 자료가 없음");
}

/// 서버가 못 주면 감지해서 빈 자료로 넘기는지 확인.
#[test]
fn unsupported_server_marks_fallback() {
    let evidence = "안녕하세요. 감사합니다 漢字";
    let plan = continuation_plan(evidence, &foreign_signal("漢字"), false);

    assert!(plan.unsupported, "서버 미지원이 표시됨");
    assert!(plan.prefix.is_empty(), "본문을 붙이지 않음");
    assert!(plan.instruction.is_empty(), "교정 지시도 붙이지 않음");
}

/// 원문 조각이 없으면 잘린 자료가 빈 값인지 확인.
#[test]
fn empty_evidence_yields_empty_prefix() {
    let plan = continuation_plan("", &foreign_signal("漢字"), true);

    assert!(
        plan.prefix.is_empty(),
        "원문 조각이 없으면 자른 자료가 없음"
    );
}

/// 반복 단위 표식으로도 깨끗한 지점을 찾는지 확인.
#[test]
fn repeated_span_signal_also_cuts() {
    let evidence = "좋아. 좋아 좋아 좋아 좋아";
    let signal = DetectionSignal::RepeatedSpan {
        start: 4,
        end: 17,
        unit: "좋아".to_owned(),
        count: 4,
    };
    let plan = continuation_plan(evidence, &signal, true);

    assert_eq!(
        plan.prefix, "",
        "반복 단위가 조각 앞에서 시작하면 앞 문장 끝이 없음"
    );
}

/// 반복 구간 뒤에 문장 끝이 더 있으면 그 앞까지만 남기는지 확인.
#[test]
fn repeated_span_after_sentence_end_keeps_prefix() {
    let evidence = "좋아. 좋아 좋아 좋아 좋아.";
    let signal = DetectionSignal::RepeatedSpan {
        start: 10,
        end: 22,
        unit: "좋아 ".to_owned(),
        count: 3,
    };
    let plan = continuation_plan(evidence, &signal, true);

    assert_eq!(
        plan.prefix, "좋아.",
        "반복 구간 앞 문장 끝까지만 남김(마지막 마침표는 안 남김)"
    );
}

/// 비율 신호처럼 표식이 없는 신호는 잘라 이어 쓰기를 하지 않는지 확인.
#[test]
fn ratio_signal_finds_no_clean_point() {
    let evidence = "이 문장은 비율로만 감지되었습니다";
    let signal = DetectionSignal::ScriptRatio {
        measured: 10,
        outside: 9,
    };
    let plan = continuation_plan(evidence, &signal, true);

    assert!(
        plan.prefix.is_empty(),
        "표식 신호가 아니면 문장 끝을 찾지 않음"
    );
}

/// 조각 안에 표식이 없으면 잘린 자료가 빈 값인지 확인.
/// 신호 좌표는 전체 스트림 기준이라 원문 조각에 쓸 수 없어, 조각 안에서 표식을 찾는다.
#[test]
fn marker_absent_from_evidence_leaves_empty_prefix() {
    let evidence = "감사합니다.";
    let plan = continuation_plan(evidence, &foreign_signal("漢字"), true);

    assert_eq!(plan.prefix, "", "표식이 조각에 없으면 자른 자료가 없음");
}

/// 실제 언어 혼합 감시 결과를 이어 쓰기에 넣어도 잘라지는지 확인.
#[test]
fn real_monitor_output_feeds_continuation_plan() {
    let text = "안녕하세요. 감사합니다 漢字로 이어 씁니다";
    let mut monitor = LanguageMixedMonitor;
    let detection = monitor.on_chunk(&chunk_with(text));
    let Detection::Found(hit) = detection else {
        panic!("언어 혼합이 감지되어야 함");
    };

    let plan = continuation_plan(&hit.evidence, &hit.signal, true);

    assert_eq!(
        plan.prefix, "안녕하세요.",
        "감시기가 준 좌표·원문 조각으로 깨끗한 지점까지 자름"
    );
    assert!(
        hit.evidence.contains("漢字"),
        "원문 조각에 문제 표식이 듦(조각 안 탐색이 성립함)"
    );
}

/// 본문 델타 조각 하나. 시험 재료.
fn chunk_with(text: &str) -> ChunkDelta {
    ChunkDelta {
        content: FieldText::Text(text.to_owned()),
        reasoning: Vec::new(),
        tool_calls: Vec::new(),
        unknown_fields: Default::default(),
        usage: None,
        finish_reason: None,
    }
}
