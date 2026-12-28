//! 한국어 계획 모드 문구. 거부 문구가 모드 이름을 밝힘.

/// 계획 모드에서 쓰기·명령 도구를 거부할 때 문구. 도구 이름을 뒤에 붙임.
pub const PLAN_MODE_WRITE_REJECTED: &str =
    "계획 모드에서는 쓰기·명령 도구를 실행하지 않습니다. 읽기·검색 도구만 사용할 수 있습니다";

/// 계획 모드 켜짐 안내 문구.
pub const PLAN_MODE_ENABLED: &str = "계획 모드를 켰습니다. 쓰기·명령 도구는 거부됩니다";

/// 계획 모드 꺼짐 안내 문구.
pub const PLAN_MODE_DISABLED: &str = "계획 모드를 껐습니다. 일반 실행 모드로 돌아갑니다";

/// `/plan` 사용법 안내 문구.
pub const PLAN_MODE_USAGE: &str = "사용법: /plan [on|off]";
