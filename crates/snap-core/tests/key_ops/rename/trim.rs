//! 이름 공백 제거 시험. 앞뒤 공백을 포함한 이름도 잘라서 맞춤.

use snap_core::config::find_api_key;
use snap_core::config::read_credentials;
use snap_core::config::save::rename_key;

use crate::materials::write_credentials;

#[test]
fn rename_matches_trimmed_names() {
    let base = tempfile::tempdir().expect("test creates temp folder");
    let text = "{\n  \"api_keys\": {\n    \"local \": \"local-value\"\n  }\n}";
    let config_dir = write_credentials(base.path(), text);

    rename_key(&config_dir, " local", " home ").expect("test renames trimmed names");

    let keys = read_credentials(&config_dir).expect("test reads saved keys");
    let home = find_api_key(&keys, "home").expect("test looks up trimmed name");
    assert_eq!(home.expose(), "local-value");
}
