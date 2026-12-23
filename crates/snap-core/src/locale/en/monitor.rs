//! 영어 감시 문구. 4종 감시기의 감지 이벤트 문구를 한곳에 모음.

/// 언어 혼합 감지 이벤트 문구.
pub const MONITOR_DETECT_LANGUAGE_MIX: &str =
    "Foreign scripts (Hanja or kana) detected in a target-language sentence";

/// 언어 이탈 감지 이벤트 문구.
pub const MONITOR_DETECT_LANGUAGE_DRIFT: &str =
    "The script ratio of a narrative sentence passed the threshold";

/// 글자 반복 감지 이벤트 문구.
pub const MONITOR_DETECT_CHAR_REPETITION: &str = "Repeated characters or suffixes detected";

/// 도구 호출 반복 감지 이벤트 문구.
pub const MONITOR_DETECT_TOOL_REPEAT: &str =
    "The same tool was called with the same arguments in a row";

/// 교정 재시도 상한 초과 문구. 상한을 넘으면 사용자에게 알리고 중단함.
pub const CORRECTION_LIMIT_EXCEEDED: &str =
    "Correction attempts exceeded the limit. Stopping and asking for review";

/// 감시 채널 드롭 표시 문구 형식. 이번 턴에 감시로 넘기지 않고 버린 요청 수를 보여 줌.
pub const MONITOR_CHANNEL_DROP: &str =
    "{count} monitor requests were dropped because the monitor task could not keep up";

/// 언어 혼합 교정 지시 문구. 대상 언어 문장으로만 다시 쓴다고 알림.
pub const CORRECTION_INSTRUCTION_LANGUAGE_MIX: &str =
    "Foreign scripts were mixed into the sentence. Please rewrite it in the target language only";

/// 언어 이탈 교정 지시 문구. 서술 문장의 문자 체계를 대상 언어로 맞춘다고 알림.
pub const CORRECTION_INSTRUCTION_LANGUAGE_DRIFT: &str =
    "The script of a narrative sentence drifted. Please rewrite it in the target language only";

/// 글자 반복 교정 지시 문구. 반복을 멈추고 다른 내용으로 쓴다고 알림.
pub const CORRECTION_INSTRUCTION_CHAR_REPETITION: &str =
    "Characters or suffixes are repeating. Please stop and write different content";

/// 도구 호출 반복 교정 지시 문구. 같은 호출을 멈추고 다음 단계로 간다고 알림.
pub const CORRECTION_INSTRUCTION_TOOL_REPEAT: &str =
    "The same tool call is repeating. Please stop and move on to the next step";

/// 그 밖 교정 지시 문구. 범주를 좁혀 다시 쓴다고 알림.
pub const CORRECTION_INSTRUCTION_OTHER: &str = "Please fix the detected problem and rewrite it";

/// 이어 쓰기 교정 지시 문구. 잘린 자리부터 대상 언어로 이어 쓴다고 알림.
pub const CORRECTION_INSTRUCTION_CONTINUATION: &str =
    "Please continue from here using only the target language";

/// 반복 지적 메시지 문구. 잘린 자리에 문제와 고칠 방향을 알림.
pub const CORRECTION_REPETITION_FEEDBACK: &str =
    "A problem was detected here. Please fix the next sentence and continue";

/// 반복 지적 근거 값 접두 문구. 감지 근거 값(`measured`)을 표시할 때 씀.
pub const CORRECTION_REPETITION_MEASURED_PREFIX: &str = "Measured";

/// 실시간 감사 기록을 파일에 남기지 못했을 때 문구.
pub const AUDIT_WRITE_FAILED: &str = "The audit record could not be kept";
