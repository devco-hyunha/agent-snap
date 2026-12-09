//! 영어 훅 문구. 훅 거부·타임아웃·직렬화 실패 사유 한 줄 문구만 둠.

/// 전훅 거부 문구. 도구 실행 전에 훅이 막았음을 밝힘.
pub const HOOK_PRE_REJECTED: &str = "A pre-run hook rejected this tool call";

/// 후훅 거부 문구. 도구 실행 후에 훅이 거부로 답했음을 밝힘.
pub const HOOK_POST_REJECTED: &str = "A post-run hook rejected this result";

/// 훅 실행 시간 상한 초과 문구. 그 훅 호출만 거부했음을 밝힘.
pub const HOOK_TIME_EXCEEDED: &str =
    "The hook exceeded its time limit, so only this hook call was rejected";

/// 훅 스크립트 엔진 기동·등록 실패 문구.
pub const HOOK_ENGINE_FAILED: &str = "The hook script engine failed to start";

/// 스크립트 결과 표식(`deny`)으로 거부로 판정된 문구.
pub const HOOK_RESULT_REJECTED: &str = "The hook script answered the deny mark";

/// 훅 입력 JSON 직렬화 실패 문구. 입력을 만들어 실행하지 못했음을 밝힘.
pub const HOOK_INPUT_SERIALIZATION_FAILED: &str = "The hook input JSON could not be built";

/// 후훅 타임아웃이 결과를 바꾸지 못했음을 밝히는 한 줄. 관측 수단으로 결과에 함께 남김.
pub const HOOK_POST_TIMEOUT_LOST: &str = "Warning: the post-run hook exceeded its time limit, so this run went unverified after the fact";

/// 승인 동작 단위 문구. 훅 스크립트 실행을 밝힘.
pub const APPROVAL_ACTION_HOOK_SCRIPT: &str = "Hook script run";

/// 콘솔 훅 승인 표식 사유 문구. 표식으로 승인된 훅 실행 한 건을 밝힘.
pub const APPROVAL_REASON_HOOK_MARK: &str = "Approved by the console hook approval mark";
