//! 영어 경로 경계·차단 문구. 파일 도구가 모델에 넘기는 사람 문구만 둠.
//!
//! 안내에는 경로를 붙이지 않음. 차단 문구는 `snap.jsonc`·`credentials.jsonc`와 `.env` 계열에 함께 씀.

/// 작업 폴더 밖 경로를 거부할 때 문구.
pub const GUARD_OUTSIDE_WORKING: &str =
    "The path is outside the working folder, so it was not handled";

/// 차단한 파일을 거부할 때 문구.
pub const GUARD_SECRET_FILE: &str = "The file is not handled by file tools, so it was not handled";

/// 링크·재파점·자리 불일치로 열기를 거부할 때 문구.
pub const GUARD_OPEN_DENIED: &str = "The path could not be opened safely, so it was not handled";

/// `.git` 경로 쓰기를 거부할 때 문구.
pub const GUARD_GIT_WRITE: &str = "Writing under .git paths is not allowed";
