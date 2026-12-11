//! 체크포인트 전역 저장소 경로 계산. 그림자 저장소는 "작업 폴더 밖"에 둠.
//!
//! 전역 기본 위치는 설정 폴더(`config_dir`) 아래. 프로젝트 식별은 "작업 폴더 이름 + 절대 경로 해시"를 붙인 폴더 이름.

use std::path::Path;
use std::path::PathBuf;

use crate::consts::checkpoint::CHECKPOINT_PROJECT_DIR_PREFIX;
use crate::consts::checkpoint::CHECKPOINT_STORE_DIR_NAME;

/// `config_dir` 아래 전역 체크포인트 기본 폴더 경로. 형식은 `<config_dir>/checkpoints`.
pub fn global_root_in(config_dir: &Path) -> PathBuf {
    config_dir.join(CHECKPOINT_STORE_DIR_NAME)
}

/// 프로젝트별 그림자 저장소 폴더 경로. 폴더 이름 형식은 `project-<이름>-<해시>`.
/// 해시는 프로젝트 폴더 절대 경로를 `hash_path`로 돌린 16자리 16진수. 이름만 같은 다른 프로젝트는 해시가 다름.
pub fn project_store_dir_in(global_root: &Path, project_dir: &Path) -> PathBuf {
    let name = project_dir
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("root");
    let key = hash_path(project_dir);
    global_root.join(format!("{CHECKPOINT_PROJECT_DIR_PREFIX}{name}-{key:016x}"))
}

/// 경로 문자열을 64비트 정수로 바꾸는 경로 해시(FNV-1a). 크레이트 의존 없이 씀.
/// 같은 입력이면 항상 같은 값. 저장소가 함께 묶이는 일은 이름과 해시가 같은 경우뿐.
pub fn hash_path(path: &Path) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = OFFSET;
    for byte in path.to_string_lossy().as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(PRIME);
    }
    hash
}
