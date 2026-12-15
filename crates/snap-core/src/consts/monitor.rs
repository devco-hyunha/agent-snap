//! 감시 상수. 감시 태스크 채널 용량과 임계값 자리만 둔다(문구는 `locale/`이 정본).

/// 감시 요청 채널 용량 칸 수. 감시 태스크로 넘기는 요청이 이 수를 넘으면 새 요청을 버린다.
pub const MONITOR_CHANNEL_CAPACITY: usize = 32;
