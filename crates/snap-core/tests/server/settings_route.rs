//! 설정 쓰기 라우트 시험. JSONC 주석·형제 필드를 유지하고 손상 파일은 덮어쓰지 않음.

use snap_core::config::SecretString;
use snap_core::server::session::RouterContext;
use snap_core::server::session::write_settings_route;

use crate::workspace::workspace;

const TOKEN: &str = "test-route-token";

/// 설정 쓰기 라우트: JSONC 주석·다른 필드를 유지하고 손상 파일은 덮어쓰지 않음.
#[test]
fn write_settings_route_preserves_jsonc_and_refuses_corrupt_file() {
    let ws = workspace();
    let path = ws.dir().join("snap.jsonc");
    let original =
        "// 사용자 주석\n{\n  \"language\": \"ko\",\n  \"agent\": { \"queue_depth\": 4 }\n}\n";
    std::fs::write(&path, original).expect("write original config");
    let context = RouterContext {
        token: SecretString::new(TOKEN.to_owned()),
    };

    let ok = write_settings_route(
        &context,
        Some("Bearer test-route-token"),
        r#"{ "queue_depth": 12 }"#,
        ws.dir(),
    );
    assert_eq!(ok.status, 200);
    let updated = std::fs::read_to_string(&path).expect("read updated config");
    assert!(updated.contains("// 사용자 주석"), "comment preserved");
    assert!(
        updated.contains("\"language\": \"ko\""),
        "sibling preserved"
    );
    assert!(updated.contains("12"), "queue_depth updated");

    let corrupt = "{ not valid jsonc";
    std::fs::write(&path, corrupt).expect("write corrupt config");
    let err = write_settings_route(
        &context,
        Some("Bearer test-route-token"),
        r#"{ "queue_depth": 8 }"#,
        ws.dir(),
    );
    assert_eq!(err.status, 500);
    assert_eq!(
        std::fs::read_to_string(&path).expect("read preserved corrupt config"),
        corrupt,
        "corrupt config must not be overwritten with empty object"
    );
}
