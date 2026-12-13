//! 감지 상한 상수. 스냅샷에 담는 파일 행 상한만 둔다.

/// 스냅샷 상한 행 수. 넘으면 초과분을 담지 않고 표시(색인 상한과 같은 관행).
pub const SNAPSHOT_MAX_ENTRIES: usize = 200;
