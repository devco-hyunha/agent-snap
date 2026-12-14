//! 2단계 색인 조립 시험. 경유한 색인 텍스트·나이 표시·상한 초과 표시를 확인한다.

use std::path::PathBuf;
use std::time::SystemTime;

use snap_core::agent::instruction_index::assemble_index;
use snap_core::agent::instruction_index::types::IndexEntry;
use snap_core::consts::instruction_index::scan::SCAN_MAX_ENTRIES;
use snap_core::locale::instruction_index::INDEX_OVER_LIMIT;
use snap_core::locale::instruction_index::INDEX_ROW_MARK;

/// 수정 시각을 유닉스 초로 받은 행 하나를 만듦.
fn entry_at(name: &str, seconds: u64) -> IndexEntry {
    IndexEntry {
        path: PathBuf::from(name),
        bytes: 10,
        modified: SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(seconds),
    }
}

#[test]
fn assembled_rows_carry_path_and_age_from_locale_keys() {
    let entries = vec![entry_at("AGENTS.md", 100)];

    let assembled = assemble_index(&entries, 160);

    assert_eq!(
        assembled.text,
        format!(
            "{} ({}초 전)",
            INDEX_ROW_MARK.replace("{}", "AGENTS.md"),
            60
        ),
        "row is the locale prefix with path and age mark"
    );
    assert_eq!(assembled.over_by, 0, "within limit reports no overflow");
    assert!(
        assembled.over_limit_notice().is_none(),
        "within limit carries no notice"
    );
}

#[test]
fn rows_past_the_scan_limit_are_dropped_and_reported() {
    let entries: Vec<IndexEntry> = (0..SCAN_MAX_ENTRIES + 5)
        .map(|index| entry_at(&format!("rules/{index}.md"), 100))
        .collect();

    let assembled = assemble_index(&entries, 200);

    let lines = assembled.text.lines().count();
    assert_eq!(
        lines, SCAN_MAX_ENTRIES,
        "only the first limit-many rows are carried"
    );
    assert_eq!(assembled.over_by, 5, "the excess row count is reported");
    assert_eq!(
        assembled.over_limit_notice(),
        Some(INDEX_OVER_LIMIT.replace("{}", &5.to_string())),
        "over-limit notice uses the locale key"
    );
}

#[test]
fn empty_scan_assembles_to_empty_text() {
    let assembled = assemble_index(&[], 100);

    assert_eq!(assembled.text, "", "no scan results assemble to empty text");
    assert_eq!(assembled.over_by, 0, "empty scan has no overflow");
}
