//! 예시 파일 시험 묶음. 검증·자리표시자·주석 안내를 파일로 나눔.
//! 시험 본문이 묶음 머리의 경로 창구만 씀.

use std::path::PathBuf;

/// 저장소 루트 예시 파일 경로. 크레이트 폴더에서 두 위.
pub(crate) fn example_file() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("snap.example.jsonc")
}

mod comments;
mod placeholders;
mod validation;
