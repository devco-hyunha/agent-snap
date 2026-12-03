//! 값 보존 시험. 이름만 바뀌고 값·다른 항목은 그대로.

use snap_core::config::find_api_key;
use snap_core::config::read_credentials;
use snap_core::config::save::rename_key;

use crate::materials::TWO_KEYS;
use crate::materials::write_credentials;

#[test]
fn rename_changes_only_named_key() {
    let base = tempfile::tempdir().expect("test creates temp folder");
    let config_dir = write_credentials(base.path(), TWO_KEYS);

    rename_key(&config_dir, "local", "home").expect("test renames key");

    let keys = read_credentials(&config_dir).expect("test reads saved keys");
    let home = find_api_key(&keys, "home").expect("test looks up renamed key");
    let studio = find_api_key(&keys, "studio").expect("test looks up kept key");
    assert_eq!(home.expose(), "local-value");
    assert_eq!(studio.expose(), "studio-value");
    assert!(find_api_key(&keys, "local").is_none());
}
