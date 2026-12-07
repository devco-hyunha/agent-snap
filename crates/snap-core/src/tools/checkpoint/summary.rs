//! 배치 상태 저장 구조 확장. 03-10 `SessionState` 칸을 채우는 데이터 타입만 둔다.
//! 목록 한곳 정본은 `CheckpointStore`이고, 여기서는 상태 스냅샷 값만 담음.

/// 배치 상태 한 건의 체크포인트 칸 값. 목록 길이와 직전 커밋 식별자만 담음.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CheckpointSummary {
    /// 보존 중인 체크포인트 개수. 상한을 넘기면 오래된 것부터 버린 뒤의 값.
    pub count: usize,

    /// 직전 체크포인트 커밋 식별자. 목록이 비면 없음.
    pub latest: Option<String>,
}
