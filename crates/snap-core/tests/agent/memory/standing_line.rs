//! 상시 층 한 줄 시험. 계획에 영향 주는 제약만 한 줄로 붙음 확인(결정 73).

use snap_core::agent::memory::standing::standing_line;

/// 제약 행 목록.
fn lines(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_owned()).collect()
}

#[test]
fn constraints_join_into_one_line() {
    let line = standing_line(&lines(&["푸시는 금지", "승인 없이 진행 금지"]));

    assert_eq!(
        line.as_deref(),
        Some("푸시는 금지 / 승인 없이 진행 금지"),
        "constraints join into a single standing line"
    );
}

#[test]
fn empty_constraints_produce_no_line() {
    let line = standing_line(&lines(&[]));

    assert_eq!(line, None, "no constraints means no standing line");
}

#[test]
fn blank_constraints_are_dropped() {
    let line = standing_line(&lines(&["푸시는 금지", "  ", ""]));

    assert_eq!(
        line.as_deref(),
        Some("푸시는 금지"),
        "blank rows are dropped from the standing line"
    );
}
