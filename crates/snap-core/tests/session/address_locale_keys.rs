//! 세션 지목 문구 키 시험. 거부·목록 제시·전환 문구가 비어 있지 않음을 확인.

use snap_core::locale::session::SESSION_ID_NOT_FOUND;
use snap_core::locale::session::SESSION_OUT_OF_SCOPE;
use snap_core::locale::session::SESSION_SWITCHED;
use snap_core::session::address_session;

use crate::workspace::workspace;

#[test]
fn selected_language_texts_are_not_empty() {
    assert!(
        !SESSION_OUT_OF_SCOPE.is_empty(),
        "refusal text is not empty"
    );
    assert!(
        !SESSION_ID_NOT_FOUND.is_empty(),
        "missing id text is not empty"
    );
    assert!(!SESSION_SWITCHED.is_empty(), "switch text is not empty");
}

#[test]
fn english_texts_are_not_empty() {
    assert!(
        !snap_core::locale::en::session::SESSION_OUT_OF_SCOPE.is_empty(),
        "english refusal text exists"
    );
    assert!(
        !snap_core::locale::en::session::SESSION_ID_NOT_FOUND.is_empty(),
        "english missing id text exists"
    );
}

#[test]
fn refusal_error_uses_locale_key_text() {
    let folder = workspace();

    let result = address_session(folder.dir(), "../escape");

    let error = result.expect_err("escape id is refused");
    assert!(
        error.to_string().contains(SESSION_OUT_OF_SCOPE.as_str()),
        "refusal reason comes from the locale key"
    );
}
