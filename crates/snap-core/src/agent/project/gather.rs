//! 계층 모으기. 작업 폴더에서 조상 방향으로 올라가며 만난 AGENTS.md를 모두 모음.

use std::io::ErrorKind;
use std::path::Path;

use crate::agent::project::hierarchy::LayerRead;
use crate::agent::project::hierarchy::LayeredRules;
use crate::consts::agent::PROJECT_RULES_FILE_NAME;

/// 작업 폴더에서 파일 시스템 루트까지 올라가며 AGENTS.md를 모두 모음.
/// 목록 순서는 작업 폴더가 앞, 조상 방향이 뒤.
#[must_use]
pub fn gather_project_rules(working_dir: &Path) -> LayeredRules {
    let mut layers = Vec::new();
    let mut current = Some(working_dir);
    while let Some(dir) = current {
        layers.push(read_layer(dir));
        current = dir.parent();
    }
    LayeredRules::new(layers)
}

/// 한 폴더의 AGENTS.md를 읽음. 결과는 03 읽기와 같은 구분(있음·없음·실패).
fn read_layer(dir: &Path) -> LayerRead {
    let path = dir.join(PROJECT_RULES_FILE_NAME);
    match std::fs::read(&path) {
        Ok(bytes) => {
            let Ok(text) = String::from_utf8(bytes) else {
                return LayerRead::Failed;
            };
            LayerRead::Present { text }
        }
        Err(error) if error.kind() == ErrorKind::NotFound => LayerRead::Missing,
        Err(_) => LayerRead::Failed,
    }
}
