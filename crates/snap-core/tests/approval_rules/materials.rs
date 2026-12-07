//! 규칙 저장 시험 재료. 임시 설정 폴더 묶음과 규칙 행 조립을 둔다.

use snap_core::tools::RuleRow;

/// 규칙 저장소 재료. 임시 설정 폴더를 들고 있다.
pub(super) struct Store {
    /// 임시 폴더. 드롭으로 지워짐.
    _temp: tempfile::TempDir,

    /// 사용자 설정 폴더 경로.
    pub(super) dir: std::path::PathBuf,
}

impl Store {
    /// 빈 임시 설정 폴더를 만듦.
    #[allow(clippy::expect_used)]
    pub(super) fn new() -> Self {
        let temp = tempfile::tempdir().expect("test creates temp folder");
        let dir = temp.path().join("config");
        std::fs::create_dir_all(&dir).expect("test creates config folder");
        Self { _temp: temp, dir }
    }

    /// 규칙 파일 텍스트를 읽음. 파일이 없으면 빈 문자열.
    #[allow(clippy::expect_used)]
    pub(super) fn read(&self) -> String {
        let path = self.dir.join("approval_rules.jsonc");
        std::fs::read_to_string(&path).unwrap_or_default()
    }

    /// 규칙 파일에 텍스트를 직접 씀.
    #[allow(clippy::expect_used)]
    pub(super) fn write_file(&self, text: &str) {
        let path = self.dir.join("approval_rules.jsonc");
        std::fs::write(&path, text).expect("test writes rules file");
    }
}

/// 규칙 한 행 묶음.
pub(super) fn row(action: &str, resource: &str, effect: &str) -> RuleRow {
    RuleRow {
        action: action.to_owned(),
        resource: resource.to_owned(),
        effect: effect.to_owned(),
    }
}
