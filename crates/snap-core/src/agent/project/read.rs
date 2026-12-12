//! 작업 폴더 루트 AGENTS.md 한 파일 읽기 창구.
//! 하위 폴더 탐색·색인·메모리·CLAUDE.md 병합 읽기는 쓰지 않음.

use std::io::ErrorKind;
use std::path::Path;

use crate::agent::project::types::ProjectRulesRead;
use crate::consts::agent::PROJECT_RULES_FILE_NAME;

/// 작업 폴더 루트의 AGENTS.md 한 파일만 읽음.
/// 파일이 없으면 파일 없음, 읽기 실패(권한·인코딩)는 읽기 실패로 나눔.
#[must_use]
pub fn read_project_rules(working_dir: &Path) -> ProjectRulesRead {
    let path = working_dir.join(PROJECT_RULES_FILE_NAME);
    match std::fs::read(&path) {
        Ok(bytes) => {
            let Ok(text) = String::from_utf8(bytes) else {
                return ProjectRulesRead::Failed;
            };
            ProjectRulesRead::Present { text }
        }
        Err(error) if error.kind() == ErrorKind::NotFound => ProjectRulesRead::Missing,
        Err(_) => ProjectRulesRead::Failed,
    }
}
