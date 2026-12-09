//! 한국어 훅 문구. 훅 거부·타임아웃·직렬화 실패 사유 한 줄 문구만 둠.

/// 전훅 거부 문구. 도구 실행 전에 훅이 막았음을 밝힘.
pub const HOOK_PRE_REJECTED: &str = "실행 전 훅이 이 도구 호출을 거부했습니다";

/// 후훅 거부 문구. 도구 실행 후에 훅이 거부로 답했음을 밝힘.
pub const HOOK_POST_REJECTED: &str = "실행 후 훅이 이 결과에 거부로 답했습니다";

/// 훅 실행 시간 상한 초과 문구. 그 훅 호출만 거부했음을 밝힘.
pub const HOOK_TIME_EXCEEDED: &str = "훅 실행 시간 상한을 넘겨 이 훅 호출만 거부했습니다";

/// 훅 스크립트 엔진 기동·등록 실패 문구.
pub const HOOK_ENGINE_FAILED: &str = "훅 스크립트 엔진을 시작할 수 없습니다";

/// 스크립트 결과 표식(`deny`)으로 거부로 판정된 문구.
pub const HOOK_RESULT_REJECTED: &str = "훅 스크립트 결과가 거부 표식으로 답했습니다";

/// 훅 입력 JSON 직렬화 실패 문구. 입력을 만들어 실행하지 못했음을 밝힘.
pub const HOOK_INPUT_SERIALIZATION_FAILED: &str = "훅 입력 JSON을 만들 수 없습니다";

/// 후훅 타임아웃이 결과를 바꾸지 못했음을 밝히는 한 줄. 관측 수단으로 결과에 함께 남김.
pub const HOOK_POST_TIMEOUT_LOST: &str =
    "경고: 후훅이 시간 상한을 넘겨 이 실행을 사후 검증하지 못했습니다";

/// 승인 동작 단위 문구. 훅 스크립트 실행을 밝힘.
pub const APPROVAL_ACTION_HOOK_SCRIPT: &str = "훅 스크립트 실행";

/// 콘솔 훅 승인 표식 사유 문구. 표식으로 승인된 훅 실행 한 건을 밝힘.
pub const APPROVAL_REASON_HOOK_MARK: &str = "콘솔 훅 승인 표식으로 승인했습니다";
