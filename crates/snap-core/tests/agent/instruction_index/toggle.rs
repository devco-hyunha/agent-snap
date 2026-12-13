//! 2층 토글 시험. 파일 기본값·세션 강제와 출처 기록을 확인한다.

use snap_core::agent::instruction_index::toggle::resolve_toggle;
use snap_core::consts::instruction_index::toggle::TOGGLE_FILE_DEFAULT;
use snap_core::consts::instruction_index::toggle::TOGGLE_SOURCE_FILE;
use snap_core::consts::instruction_index::toggle::TOGGLE_SOURCE_SESSION;

#[test]
fn without_session_override_the_file_default_wins() {
    let verdict = resolve_toggle(None);

    assert_eq!(
        verdict.enabled, TOGGLE_FILE_DEFAULT,
        "no session override uses the file default"
    );
    assert_eq!(
        verdict.source, TOGGLE_SOURCE_FILE,
        "the source layer is recorded as the file layer"
    );
}

#[test]
fn session_override_forces_on_and_records_its_source() {
    let verdict = resolve_toggle(Some(true));

    assert!(verdict.enabled, "session force turns it on");
    assert_eq!(
        verdict.source, TOGGLE_SOURCE_SESSION,
        "the source layer is recorded as the session layer"
    );
}

#[test]
fn session_override_forces_off_and_records_its_source() {
    let verdict = resolve_toggle(Some(false));

    assert!(!verdict.enabled, "session force turns it off");
    assert_eq!(
        verdict.source, TOGGLE_SOURCE_SESSION,
        "the source layer is recorded as the session layer"
    );
}
