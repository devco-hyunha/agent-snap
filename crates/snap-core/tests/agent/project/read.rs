//! AGENTS.md 읽기 구분 시험. 파일 없음·읽기 실패·빈 파일만 확인.

use snap_core::agent::ProjectRulesRead;
use snap_core::agent::read_project_rules;
use snap_core::locale::agent::PROJECT_RULES_FAILED;
use snap_core::locale::agent::PROJECT_RULES_MISSING;

use crate::project::materials::working_folder;
use crate::project::materials::write_bytes;

#[test]
fn missing_file_reads_as_missing() {
    let (_temp, dir) = working_folder();

    let got = read_project_rules(dir.as_path());

    assert_eq!(
        got,
        ProjectRulesRead::Missing,
        "no AGENTS.md in the working folder reads as missing"
    );
    assert_eq!(
        got.notice(),
        Some(PROJECT_RULES_MISSING.as_str()),
        "missing carries the missing notice"
    );
    assert!(got.rules_text().is_none(), "missing carries no rules text");
}

#[test]
fn unreadable_file_reads_as_failed() {
    let (_temp, dir) = working_folder();
    write_bytes(dir.as_path(), "AGENTS.md", &[0xff, 0xfe, 0x00, 0x01]);

    let got = read_project_rules(dir.as_path());

    assert_eq!(
        got,
        ProjectRulesRead::Failed,
        "non-utf8 bytes read as failed"
    );
    assert_eq!(
        got.notice(),
        Some(PROJECT_RULES_FAILED.as_str()),
        "failed carries the failed notice"
    );
    assert_ne!(
        got.notice(),
        Some(PROJECT_RULES_MISSING.as_str()),
        "failed notice differs from the missing notice"
    );
}

#[test]
fn empty_file_carries_no_rules_text() {
    let (_temp, dir) = working_folder();
    write_bytes(dir.as_path(), "AGENTS.md", b"");

    let got = read_project_rules(dir.as_path());

    assert!(
        matches!(got, ProjectRulesRead::Present { .. }),
        "empty file is a present file: {got:?}"
    );
    assert!(
        got.rules_text().is_none(),
        "empty file carries no rules text"
    );
    assert_eq!(
        got.notice_text(),
        Some(PROJECT_RULES_MISSING.to_owned()),
        "empty file shows the missing notice"
    );
}

#[test]
fn reads_only_root_file_and_keeps_original_text() {
    let (_temp, dir) = working_folder();
    let rules = "규범 한 줄\n\n들여쓰기\t탭";
    write_bytes(dir.as_path(), "AGENTS.md", rules.as_bytes());
    write_bytes(dir.as_path(), "sub/AGENTS.md", "하위 폴더 파일".as_bytes());

    let got = read_project_rules(dir.as_path());

    assert_eq!(
        got.rules_text(),
        Some(rules.to_owned()),
        "root file text is read as the original text"
    );
    let notice = got.notice_text().unwrap_or_default();
    assert!(
        !notice.contains("하위"),
        "root read carries no sub folder text: {notice}"
    );
}
