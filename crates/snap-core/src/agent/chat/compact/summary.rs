//! 요약 응답 검증. 구조화 템플릿(목표·결정·작업 상태·다음 행동·관련 파일) 형식 검사만 맡음.
//! 요약 생성(모델 호출)은 호출부가 넣고, 여기서는 템플릿 미충족을 거부 판정함.

use crate::locale::compact::COMPACT_SUMMARY_EMPTY;
use crate::locale::compact::COMPACT_TEMPLATE_MISSING;

/// 요약 템플릿 절 제목 목록. 하나라도 빠지면 미충족으로 거부.
pub const TEMPLATE_SECTIONS: [&str; 5] = ["목표", "결정", "작업 상태", "다음 행동", "관련 파일"];

/// 검증 실패 이유. 값 대신 이유만 밝힘.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SummaryProblem {
    /// 응답이 비었음.
    Empty,

    /// 템플릿 절이 빠짐.
    MissingSections,
}

/// 요약 응답을 구조화 템플릿으로 검증함. 통과하면 참.
pub fn validate_summary(text: &str) -> Result<(), SummaryProblem> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(SummaryProblem::Empty);
    }
    let all_present = TEMPLATE_SECTIONS
        .iter()
        .all(|section| trimmed.contains(section));
    if all_present {
        return Ok(());
    }
    Err(SummaryProblem::MissingSections)
}

/// 검증 실패를 사용자에게 밝힐 문구로 옮김. 로케일 키만 씀.
#[must_use]
pub fn problem_text(problem: &SummaryProblem) -> &'static str {
    match problem {
        SummaryProblem::Empty => COMPACT_SUMMARY_EMPTY.as_str(),
        SummaryProblem::MissingSections => COMPACT_TEMPLATE_MISSING.as_str(),
    }
}
