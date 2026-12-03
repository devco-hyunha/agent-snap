//! 연 자리 불일치 거부 시험. 연 손잡이가 다른 경로와 만나면 거부함.

use std::fs::File;

use snap_core::tools::OpenDenied;
use snap_core::tools::verify_opened_location;

#[test]
fn opened_location_rejects_different_regular_file() {
    let workspace = crate::materials::Workspace::new();
    let path_a = workspace.write_file("a.txt", "A본문");
    let path_b = workspace.write_file("b.txt", "B본문");
    let opened = File::open(&path_a).expect("test opens first file");

    let mismatch = verify_opened_location(&opened, &path_b);
    assert!(
        matches!(mismatch, Err(OpenDenied)),
        "opened handle must not match a different path"
    );

    let matched = verify_opened_location(&opened, &path_a);
    assert!(
        matched.is_ok(),
        "opened handle must match its own path: {matched:?}"
    );
}
