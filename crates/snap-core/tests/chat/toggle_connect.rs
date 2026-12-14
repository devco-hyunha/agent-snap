//! 2층 토글 연결 시험. `resolve_toggle`을 호출해 지시 색인 켜짐 여부와 출처를 정하고,
//! 토글 상태 표시 문구가 켜짐 여부와 출처 층을 함께 보여 줌을 확인한다.

use snap_core::agent::chat::is_session_overridden;
use snap_core::agent::chat::toggle_enabled_for;
use snap_core::agent::chat::toggle_state_text;
use snap_core::consts::instruction_index::toggle::TOGGLE_SOURCE_FILE;
use snap_core::consts::instruction_index::toggle::TOGGLE_SOURCE_SESSION;

#[test]
fn file_default_toggle_is_enabled() {
    // 세션 강세가 없으면 파일 기본값(켜짐)을 씀.
    assert!(
        toggle_enabled_for(None),
        "without a session override the file default is used"
    );
    assert!(
        !is_session_overridden(None),
        "no session override means the file layer decides"
    );
}

#[test]
fn session_override_forces_the_toggle() {
    // 세션 층이 꺼짐을 강제하면 꺼짐.
    assert!(
        !toggle_enabled_for(Some(false)),
        "a session override forces the toggle off"
    );
    assert!(
        is_session_overridden(Some(false)),
        "a session override is reported"
    );
    // 세션 층이 켜짐을 강제하면 켜짐.
    assert!(
        toggle_enabled_for(Some(true)),
        "a session override can also force the toggle on"
    );
}

#[test]
fn toggle_state_text_shows_on_and_source() {
    let text = toggle_state_text(true, TOGGLE_SOURCE_FILE);
    assert!(text.contains("켜짐"), "the state text shows the on state");
    assert!(
        text.contains("파일 기본값"),
        "the state text shows the file source"
    );
}

#[test]
fn toggle_state_text_shows_off_and_session_source() {
    let text = toggle_state_text(false, TOGGLE_SOURCE_SESSION);
    assert!(text.contains("꺼짐"), "the state text shows the off state");
    assert!(
        text.contains("세션 강제"),
        "the state text shows the session source"
    );
}
