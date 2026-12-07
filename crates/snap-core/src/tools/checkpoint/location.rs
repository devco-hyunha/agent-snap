//! 체크포인트 그림자 저장소 위치 계산 한곳 정본.
//!
//! "프로젝트 저장소 무접촉"이 구조적으로 성립하도록, 그림자 저장소는
//! 항상 "전역 기본 폴더 아래 프로젝트별 폴더"에만 만든다. 작업 폴더에는
//! 어떤 파일·폴더도 만들거나 고치지 않으므로, 프로젝트 `git` 저장소가 있는
//! 폴더라도 인덱스·`HEAD`·브랜치가 함께 움직일 수 없다.
//!
//! "전역"의 기준은 컨텍스트에 주입된 `config_dir`이다. 제품에서는 사용자 홈
//! 아래 전역 경로가 들어오고, 시험은 임시 폴더를 주입한다.

use std::path::Path;
use std::path::PathBuf;

use crate::config::checkpoint_paths::global_root_in;
use crate::config::checkpoint_paths::project_store_dir_in;

/// 그림자 저장소가 위치할 "작업 폴더 밖" 전역 프로젝트별 폴더 경로.
///
/// 프로젝트 식별은 작업 폴더 절대 경로의 해시라, 같은 프로젝트는 항상 같은
/// 폴더로 모이고 다른 프로젝트는 다른 폴더로 갈린다.
pub fn shadow_dir_for(config_dir: &Path, working_dir: &Path) -> PathBuf {
    let global_root = global_root_in(config_dir);
    project_store_dir_in(&global_root, &normalized(working_dir))
}

/// 작업 폴더 절대 경로를 정규화. 심볼릭 링크나 `..`가 섞인 경로가 해시를 갈라
/// 같은 프로젝트에 저장소가 둘로 생기는 일을 막는다.
fn normalized(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}
