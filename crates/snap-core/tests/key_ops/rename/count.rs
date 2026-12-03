//! 개수 보존 시험. 이름 변경 뒤에도 항목 수가 그대로.

use snap_core::config::read_credentials;
use snap_core::config::save::rename_key;

use crate::materials::TWO_KEYS;
use crate::materials::write_credentials;

#[test]
fn rename_keeps_entry_count() {
    let base = tempfile::tempdir().expect("test creates temp folder");
    let config_dir = write_credentials(base.path(), TWO_KEYS);

    rename_key(&config_dir, "studio", "lab").expect("test renames key");

    let keys = read_credentials(&config_dir).expect("test reads saved keys");
    assert_eq!(keys.len(), 2);
}
