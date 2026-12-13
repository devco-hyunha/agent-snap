//! 요약 응답 검증 시험. 구조화 템플릿 형식 검사와 빈 응답 거부 확인.

use snap_core::agent::chat::compact::summary::SummaryProblem;
use snap_core::agent::chat::compact::summary::TEMPLATE_SECTIONS;
use snap_core::agent::chat::compact::summary::problem_text;
use snap_core::agent::chat::compact::summary::validate_summary;

/// 템플릿 절이 모두 들어 있는 요약 응답.
fn full_summary() -> String {
    let sections: Vec<String> = TEMPLATE_SECTIONS
        .iter()
        .map(|section| format!("## {section}\n내용 한 줄"))
        .collect();
    sections.join("\n\n")
}

#[test]
fn complete_template_passes() {
    let result = validate_summary(&full_summary());

    assert!(result.is_ok(), "all sections present passes");
}

#[test]
fn empty_response_is_rejected_with_locale_text() {
    let result = validate_summary("   ");

    assert_eq!(
        result,
        Err(SummaryProblem::Empty),
        "blank response is empty"
    );
    assert!(
        !problem_text(&SummaryProblem::Empty).is_empty(),
        "empty problem has a notice text"
    );
}

#[test]
fn missing_sections_are_rejected() {
    let result = validate_summary("## 목표\n내용만 있고 나머지 절 없음");

    assert_eq!(
        result,
        Err(SummaryProblem::MissingSections),
        "missing sections fail"
    );
    assert!(
        !problem_text(&SummaryProblem::MissingSections).is_empty(),
        "missing sections have a notice text"
    );
}

#[test]
fn template_sections_cover_the_five_required_fields() {
    // 5개 필드가 모두 본문에 있는 요약만 통과하고, 하나라도 빠지면 거부되는지 동작으로 확인.
    // 필드 개수 상수에만 의존하지 않고 validate_summary의 판정을 직접 본다.
    let sections = ["목표", "결정", "작업 상태", "다음 행동", "관련 파일"];

    for dropped in 0..sections.len() {
        let body: String = sections
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != dropped)
            .map(|(_, section)| format!("## {section}\n내용"))
            .collect::<Vec<String>>()
            .join("\n\n");

        assert_eq!(
            validate_summary(&body),
            Err(SummaryProblem::MissingSections),
            "summary without `{}` is rejected",
            sections[dropped]
        );
    }
}
