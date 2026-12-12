//! 한국어 경로 경계·차단 문구. 파일 도구가 모델에 넘기는 사람 문구만 둠.
//!
//! 안내에는 경로를 붙이지 않음. 차단 문구는 `snap.jsonc`·`credentials.jsonc`와 `.env` 계열에 함께 씀.

/// 작업 폴더 밖 경로를 거부할 때 문구.
pub const GUARD_OUTSIDE_WORKING: &str = "작업 폴더를 벗어나는 경로라 처리하지 않았습니다";

/// 차단한 파일을 거부할 때 문구.
pub const GUARD_SECRET_FILE: &str = "다루지 않는 파일이라 처리하지 않았습니다";

/// 링크·재파점·자리 불일치로 열기를 거부할 때 문구.
pub const GUARD_OPEN_DENIED: &str = "경로를 안전하게 열 수 없어 처리하지 않았습니다";

/// `.git` 경로 쓰기를 거부할 때 문구.
pub const GUARD_GIT_WRITE: &str = ".git 경로에는 쓰지 않습니다";
