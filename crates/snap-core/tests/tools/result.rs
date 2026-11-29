//! T1 시험: 도구 결과 생성 책임. 성공·실패·잘림 생성과 표시 확인.

use snap_core::tools::ToolOutcome;
use snap_core::tools::failure;
use snap_core::tools::success;
use snap_core::tools::truncate_outcome;

#[test]
fn success_outcome_shows_content_only() {
    let outcome = success("파일 본문".to_owned());

    assert_eq!(
        outcome.to_string(),
        "파일 본문",
        "success shows content only"
    );
}

#[test]
fn failure_outcome_shows_error_prefix_with_reason() {
    let outcome = failure("파이가 없습니다".to_owned());

    assert_eq!(
        outcome.to_string(),
        "오류: 파이가 없습니다",
        "failure shows one line with reason"
    );
}

#[test]
fn truncate_keeps_content_under_limit_as_success() {
    let outcome = truncate_outcome("짧은 본문", 20);

    assert_eq!(
        outcome,
        success("짧은 본문".to_owned()),
        "under limit is success"
    );
}

#[test]
fn truncate_marks_cut_chars_over_limit() {
    let outcome = truncate_outcome("가나다라마바사", 4);

    let ToolOutcome::Truncated {
        content,
        truncated_chars,
    } = &outcome
    else {
        panic!("test truncates over limit");
    };

    assert_eq!(content, "가나다라", "keeps only the limit chars");
    assert_eq!(*truncated_chars, 3, "reports the cut char count");
    assert!(
        outcome.to_string().contains("(잘린 글자 수) 3"),
        "display states truncation"
    );
}

#[test]
fn truncate_counts_multibyte_by_chars() {
    let outcome = truncate_outcome("가나다", 2);

    assert!(
        matches!(&outcome, ToolOutcome::Truncated { content, truncated_chars } if content == "가나" && *truncated_chars == 1),
        "multibyte text cuts by char count"
    );
}
