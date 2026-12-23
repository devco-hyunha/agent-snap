//! 한국어 감시 문구. 4종 감시기의 감지 이벤트 문구를 한곳에 모음.

/// 언어 혼합 감지 이벤트 문구.
pub const MONITOR_DETECT_LANGUAGE_MIX: &str = "대상 언어 문장에서 한자·가나가 감지되었습니다";

/// 언어 이탈 감지 이벤트 문구.
pub const MONITOR_DETECT_LANGUAGE_DRIFT: &str = "서술 문장의 문자 체계 비율이 기준을 넘었습니다";

/// 글자 반복 감지 이벤트 문구.
pub const MONITOR_DETECT_CHAR_REPETITION: &str = "같은 글자·접미 반복이 감지되었습니다";

/// 도구 호출 반복 감지 이벤트 문구.
pub const MONITOR_DETECT_TOOL_REPEAT: &str =
    "같은 도구를 같은 인자로 연속 호출하는 패턴이 감지되었습니다";

/// 교정 재시도 상한 초과 문구. 상한을 넘으면 사용자에게 알리고 중단함.
pub const CORRECTION_LIMIT_EXCEEDED: &str = "교정 시도가 상한을 넘었습니다. 중단을 확인해 주세요";

/// 감시 채널 드롭 표시 문구 형식. 이번 턴에 감시로 넘기지 않고 버린 요청 수를 보여 줌.
pub const MONITOR_CHANNEL_DROP: &str = "감시 요청 {count}건이 처리를 기다리지 못해 버려졌습니다";

/// 언어 혼합 교정 지시 문구. 대상 언어 문장으로만 다시 쓴다고 알림.
pub const CORRECTION_INSTRUCTION_LANGUAGE_MIX: &str =
    "대상 언어 문장에서 한자·가나가 섞였습니다. 대상 언어로만 다시 써 주세요";

/// 언어 이탈 교정 지시 문구. 서술 문장의 문자 체계를 대상 언어로 맞춘다고 알림.
pub const CORRECTION_INSTRUCTION_LANGUAGE_DRIFT: &str =
    "서술 문장의 문자 체계가 섞였습니다. 대상 언어로만 다시 써 주세요";

/// 글자 반복 교정 지시 문구. 반복을 멈추고 다른 내용으로 쓴다고 알림.
pub const CORRECTION_INSTRUCTION_CHAR_REPETITION: &str =
    "같은 글자·접미가 반복되고 있습니다. 반복을 멈추고 다른 내용으로 써 주세요";

/// 도구 호출 반복 교정 지시 문구. 같은 호출을 멈추고 다음 단계로 간다고 알림.
pub const CORRECTION_INSTRUCTION_TOOL_REPEAT: &str =
    "같은 도구 호출이 반복되고 있습니다. 같은 호출을 멈추고 다음 단계로 진행해 주세요";

/// 그 밖 교정 지시 문구. 범주를 좁혀 다시 쓴다고 알림.
pub const CORRECTION_INSTRUCTION_OTHER: &str = "감지된 문제를 고쳐 다시 써 주세요";

/// 이어 쓰기 교정 지시 문구. 잘린 자리부터 대상 언어로 이어 쓴다고 알림.
pub const CORRECTION_INSTRUCTION_CONTINUATION: &str =
    "여기부터 대상 언어 문장으로만 이어 써 주세요";

/// 반복 지적 메시지 문구. 잘린 자리에 문제와 고칠 방향을 알림.
pub const CORRECTION_REPETITION_FEEDBACK: &str =
    "여기에서 감지된 문제가 있습니다. 다음 문장을 고쳐 이어 주세요";

/// 반복 지적 근거 값 접두 문구. 감지 근거 값(`measured`)을 표시할 때 씀.
pub const CORRECTION_REPETITION_MEASURED_PREFIX: &str = "판정 근거";

/// 실시간 감사 기록을 파일에 남기지 못했을 때 문구.
pub const AUDIT_WRITE_FAILED: &str = "감사 기록을 남길 수 없습니다";
