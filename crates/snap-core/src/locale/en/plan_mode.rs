//! 영어 계획 모드 문구. 거부 문구가 모드 이름을 밝힘.

/// 계획 모드에서 쓰기·명령 도구를 거부할 때 문구. 도구 이름을 뒤에 붙임.
pub const PLAN_MODE_WRITE_REJECTED: &str =
    "Plan mode does not run write or command tools. Only read and search tools are allowed";
