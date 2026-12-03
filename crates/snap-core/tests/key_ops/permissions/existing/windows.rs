//! Windows 기존 자격 파일 접근목록 보존 시험.

use snap_core::config::save::add_key;

#[test]
fn existing_credentials_permissions_stay() {
    let base = tempfile::tempdir().expect("test creates temp folder");
    let config_dir = base.path().join("snap");
    std::fs::create_dir_all(&config_dir).expect("test creates config folder");
    let path = config_dir.join("credentials.jsonc");
    std::fs::write(
        &path,
        "{\n  \"api_keys\": {\n    \"local\": \"old\"\n  }\n}",
    )
    .expect("test writes credentials");

    let before_acl = {
        let who = std::process::Command::new("whoami")
            .args(["/user", "/fo", "csv", "/nh"])
            .output()
            .expect("test reads whoami");
        assert!(who.status.success(), "whoami must succeed");
        let text = String::from_utf8_lossy(&who.stdout);
        let sid = text
            .split(',')
            .next_back()
            .map(str::trim)
            .map(|value| value.trim_matches('"'))
            .expect("test parses sid");
        let grant = format!("*{sid}:(R)");
        let narrow = std::process::Command::new("icacls")
            .arg(&path)
            .args(["/inheritance:r", "/grant:r", &grant, "/Q"])
            .output()
            .expect("test narrows acl");
        assert!(
            narrow.status.success(),
            "narrow acl must succeed: {}",
            String::from_utf8_lossy(&narrow.stderr)
        );
        let output = std::process::Command::new("icacls")
            .arg(&path)
            .output()
            .expect("test reads acl before save");
        assert!(output.status.success(), "icacls before must succeed");
        String::from_utf8_lossy(&output.stdout).into_owned()
    };

    add_key(&config_dir, "studio", "studio-value").expect("test adds key to existing file");

    let output = std::process::Command::new("icacls")
        .arg(&path)
        .output()
        .expect("test reads acl after save");
    assert!(output.status.success(), "icacls after must succeed");
    let after = String::from_utf8_lossy(&output.stdout);
    assert!(
        acl_body_same(&before_acl, &after),
        "existing windows acl must stay\nbefore={before_acl}\nafter={after}"
    );
    assert!(
        !after.to_lowercase().contains("everyone"),
        "everyone must not return after replace: {after}"
    );
}

fn acl_body_same(before: &str, after: &str) -> bool {
    normalize_acl(before) == normalize_acl(after)
}

fn normalize_acl(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter(|line| !line.starts_with("Successfully"))
        .collect::<Vec<_>>()
        .join("\n")
        .to_ascii_lowercase()
}
