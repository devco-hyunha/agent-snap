//! 감사 기록 파일 자리 확인. 세션 폴더 아래 잡히고 기존 세션 로그 이름과 겹치지 않는지 본다.

use snap_core::server::audit::store::audit_file_in;
use snap_core::session::session_file_in;

use crate::audit_materials::audit_extension;
use crate::workspace::workspace;

const SESSION_ID: &str = "sess-audit-place";

/// 감사 파일 경로가 세션 폴더 아래 `<세션 ID>.audit.jsonl`로 잡힘.
#[test]
fn audit_file_sits_beside_the_session_file() {
    let ws = workspace();

    let name = audit_file_in(ws.dir(), SESSION_ID)
        .file_name()
        .map(|value| value.to_string_lossy().into_owned())
        .expect("test reads the file name");

    assert_eq!(
        name,
        format!("{SESSION_ID}.{}", audit_extension()),
        "audit file name carries the audit extension"
    );
}

/// 감사 파일 이름이 세션 로그 파일 이름과 다름. 겹치면 세션 로그를 덮어 씀.
#[test]
fn audit_file_does_not_share_the_session_log_name() {
    let ws = workspace();

    let audit = audit_file_in(ws.dir(), SESSION_ID);
    let session = session_file_in(ws.dir(), SESSION_ID);

    assert_ne!(audit, session, "audit keeps its own file");
    assert!(
        audit.starts_with(
            session_file_in(ws.dir(), "")
                .parent()
                .expect("test reads parent")
        ),
        "audit sits in the session folder"
    );
}
