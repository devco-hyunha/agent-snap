//! /compact 2단 압축 상수. 상한·폴백 판정 값만 둠(문구는 `locale/`이 정본).

/// 요약 압축 반복 상한. 초과 뒤에는 백오프로 다음 시도를 미룸(결정 71).
pub const COMPACT_MAX_ATTEMPTS: u32 = 3;

/// 백오프 대기 배수. 상한 초과 뒤 다음 시도는 이 배수만큼 대화가 더 자란 뒤.
pub const COMPACT_BACKOFF_MULTIPLIER: usize = 4;

/// 최근 꼬리 보존 메시지 수. 이 수만큼의 마지막 메시지는 어떤 단에서도 자르지 않음.
pub const COMPACT_TAIL_MESSAGES: usize = 3;

/// 1단 잘라내기가 결과를 건드리는 최소 글자 수. 이보다 큰 도구 결과만 자름.
pub const COMPACT_PRUNE_MIN_CHARS: usize = 1024;

/// 1단 잘라내기 앞쪽 보존 글자 수. 잘린 자리 앞은 원문 그대로.
pub const COMPACT_PRUNE_HEAD_CHARS: usize = 256;

/// 1단 잘라내기 뒤쪽 보존 글자 수. 잘린 자리 뒤는 원문 그대로.
pub const COMPACT_PRUNE_TAIL_CHARS: usize = 128;
