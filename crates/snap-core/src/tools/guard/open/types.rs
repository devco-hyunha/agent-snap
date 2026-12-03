//! 보호 열기의 타입 정의.

use std::path::PathBuf;

/// 열기·자리 확인에 걸린 거부.
#[derive(Debug, Clone, Copy)]
pub struct OpenDenied;

/// 경계 검사를 통과한 뒤 여는 보호 경로.
#[derive(Debug)]
pub struct OpenPath {
    pub(super) root: PathBuf,
    pub(super) target: PathBuf,
}
