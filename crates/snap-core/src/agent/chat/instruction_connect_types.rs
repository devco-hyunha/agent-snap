//! 요청 경계 지시 색인 갱신 창구 데이터 타입. 스냅샷·보존 상태·갱신 결과만 담고 로직은 두지 않음.

use crate::agent::instruction_index::preserve::LastGood;
use crate::agent::instruction_index::snapshot::Snapshot;

/// 요청 경계 지시 색인 갱신 상태. 마지막 스냅샷과 파일별 마지막 정상본을 들고 다님.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InstructionConnectState {
    /// 마지막에 확인한 지시 파일 스냅샷. 첫 확인 전에는 빈 스냅샷.
    pub snapshot: Snapshot,

    /// 파일별 마지막 정상본 보존 상태. 경로 → 정상본.
    pub last_good: Vec<LastGoodRow>,
}

/// 한 지시 파일의 마지막 정상본 행. 경로와 보존 상태를 함께 담음.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LastGoodRow {
    /// 지시 파일 경로.
    pub path: String,

    /// 마지막 정상본 보존 상태.
    pub last_good: LastGood,
}

/// 요청 경계 한 번의 갱신 결과. 이번 턴에 주입할 지시 텍스트와 표시 재료.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstructionConnectOutcome {
    /// 이번 턴에 주입할 지시 텍스트(행마다 한 줄, 요청 앞에 고정).
    pub text: String,

    /// 이번 턴에 바뀐 파일 수.
    pub changed: usize,

    /// 이번 턴에 읽기에 실패해 마지막 정상본을 쓴 파일 수.
    pub preserved: usize,
}
