//! 감시 상수. 감시 태스크 채널 용량, 언어 혼합 제외 표식, 임계값 자리만 둔다(문구는 `locale/`이 정본).

/// 감시 요청 채널 용량 칸 수. 감시 태스크로 넘기는 요청이 이 수를 넘으면 새 요청을 버린다.
pub const MONITOR_CHANNEL_CAPACITY: usize = 32;

/// 언어 혼합 제외 표식. 코드 블록·인라인 코드를 여는 표식(백틱).
pub const LANGUAGE_MIX_CODE_FENCE: char = '`';

/// 언어 혼합 경로 제외 표식. 유닉스 경로 슬래시(`/`).
pub const LANGUAGE_MIX_SLASH: char = '/';

/// 언어 혼합 경로 제외 표식. 윈도우 경로 역슬래시(`\`).
pub const LANGUAGE_MIX_BACKSLASH: char = '\\';

/// 언어 이탈 비율 기준 어 수. 이 수 이하인 짧은 줄은 비율에서 뺀다.
pub const LANGUAGE_DRIFT_MIN_WORDS: usize = 4;

/// 언어 이탈 임계값 백분율. 기준 문자 중 이탈 비중이 이 수를 넘으면 감지한다.
pub const LANGUAGE_DRIFT_THRESHOLD_PERCENT: usize = 50;

/// 글자 반복 임계값. 반복 단위가 이 수 번 이상 이어지면 감지한다.
pub const REPETITION_MIN_COUNT: usize = 4;

/// 짧은 구분자 반복 임계값. 공백·구두점 묶음이 이 수 번 이상 이어지면 감지한다.
pub const REPETITION_PUNCTUATION_MIN_COUNT: usize = 3;

/// 도구 호출 반복 임계값. 같은 도구·같은 인자 호출이 이 수 번 이상 이어지면 감지한다.
pub const TOOL_REPEAT_MIN_COUNT: usize = 3;

/// 원문 조각 발췌 상한(글자 수). 문장/줄 원문 조각이 이 수를 넘으면 좌우 끝을 잘라 싣는다.
/// 근거: 세션 로그 한 줄과 교정 루프 입력의 가독성을 함께 보는 값(05-2 T5 결정).
pub const EVIDENCE_SNIPPET_MAX_CHARS: usize = 200;
