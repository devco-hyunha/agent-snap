//! 체크포인트 전역 저장소 경로 계산. 그림자 저장소를 "작업 폴더 밖"에 두기에 맡음.
//!
//! 전역 기본 위치는 설정 폴더(`config_dir`) 아래이다. 제품에서 `config_dir`는
//! 사용자 홈 아래 전역 경로(Windows `%APPDATA%\snap`, 리눅스 `~/.config/snap`)이고,
//! 시험은 임시 폴더를 `config_dir`로 주입하므로 실제 사용자 홈에 쓰지 않는다.
//! 프로젝트 식별은 "작업 폴더 이름 + 절대 경로 해시"를 붙인 폴더 이름으로 한다.

use std::path::Path;
use std::path::PathBuf;

use crate::consts::checkpoint::CHECKPOINT_PROJECT_DIR_PREFIX;
use crate::consts::checkpoint::CHECKPOINT_STORE_DIR_NAME;

/// `config_dir` 아래 전역 체크포인트 기본 폴더 경로.
///
/// 형식은 `<config_dir>/checkpoints`. 제품에서는 사용자 홈 아래 전역 경로가
/// 그대로 이어지고, 시험에서는 임시 폴더 아래에 생김.
pub fn global_root_in(config_dir: &Path) -> PathBuf {
    config_dir.join(CHECKPOINT_STORE_DIR_NAME)
}

/// 프로젝트별 그림자 저장소 폴더 경로. 전역 기본 폴더 아래 하나씩 만든다.
///
/// 폴더 이름 형식은 `project-<이름>-<해시>`이고, 해시는 프로젝트 폴더 절대 경로를
/// `hash_path`로 돌린 16자리 16진수다. 이름만 같은 다른 프로젝트는 해시가 달라
/// 서로 다른 폴더로 갈린다.
pub fn project_store_dir_in(global_root: &Path, project_dir: &Path) -> PathBuf {
    let name = project_dir
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("root");
    let key = hash_path(project_dir);
    global_root.join(format!("{CHECKPOINT_PROJECT_DIR_PREFIX}{name}-{key:016x}"))
}

/// 경로 문자열을 64비트 정수로 바꾸는 경로 해시. 크레이트 의존 없이 쓴다.
///
/// FNV-1a 64비트: 같은 입력이면 항상 같은 값이 나온다. 해시가 우연히 겹쳐도
/// "이름까지 같은" 프로젝트만 함께 묶이므로, 서로 다른 프로젝트 저장소가
/// 조용히 합쳐질 위험은 이름과 해시가 같은 경우뿐이다.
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
