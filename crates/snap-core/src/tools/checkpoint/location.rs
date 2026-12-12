//! 체크포인트 그림자 저장소 위치 계산 한곳 정본.
//!
//! 그림자 저장소는 "전역 기본 폴더 아래 프로젝트별 폴더"에만 씀. 작업 폴더에는
//! 파일·폴더를 만들거나 고치지 않음. "전역"의 기준은 컨텍스트에 주입된 `config_dir`.

use std::path::Path;
use std::path::PathBuf;

use crate::config::checkpoint_paths::global_root_in;
use crate::config::checkpoint_paths::project_store_dir_in;

/// 그림자 저장소가 위치할 "작업 폴더 밖" 전역 프로젝트별 폴더 경로.
/// 프로젝트 식별은 작업 폴더 절대 경로의 해시. 같은 프로젝트는 같은 폴더, 다른 프로젝트는 다른 폴더.
pub fn shadow_dir_for(config_dir: &Path, working_dir: &Path) -> PathBuf {
    let global_root = global_root_in(config_dir);
    project_store_dir_in(&global_root, &normalized(working_dir))
}

/// 작업 폴더 절대 경로를 정규화. 심볼릭 링크나 `..`가 섞이면 해시가 갈려
/// 같은 프로젝트의 저장소가 둘로 생김.
fn normalized(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}
