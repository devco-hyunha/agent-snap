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

/// 교정 재시도 상한 기본값. 감지 후 자동 교정의 최대 시도 횟수(05-3, 2026-12-16 결정).
pub const CORRECTION_MAX_ATTEMPTS: u32 = 3;

/// 이어 쓰기 잘림 기준 문장 끝 표식. 이 표식 뒤부터가 깨끗한 지점.
pub const CONTINUATION_SENTENCE_ENDS: [char; 4] = ['.', '!', '?', ':'];

/// 언어 감시 온도 낮추기 배율. 원래 온도에 이 수를 곱해 낮춘 온도를 씀.
pub const SAMPLING_LANGUAGE_TEMPERATURE_FACTOR: f64 = 0.5;

/// 언어 감시 반복 벌점 강도. 같은 문구를 반복하지 못하게 누르는 크기.
pub const SAMPLING_LANGUAGE_REPETITION_PENALTY: f64 = 0.8;

/// 추론 반복 감시 온도 올리기 배율. 원래 온도에 이 수를 더한 온도를 씀.
pub const SAMPLING_REASONING_TEMPERATURE_BONUS: f64 = 0.3;

/// 추론 반복 감시 반복 벌점 강도. 같은 문구를 반복하지 못하게 누르는 크기.
pub const SAMPLING_REASONING_REPETITION_PENALTY: f64 = 1.0;

/// 교정 메시지에 싣는 근거 값 글자 상한. 이 수를 넘으면 잘라 싣음.
/// 반복 지적 본문과 재생성 지시 접미가 같은 상한을 씀(같은 지식: 근거 값은 짧게만 싣음).
pub const CORRECTION_MEASURED_MAX_CHARS: usize = 60;
