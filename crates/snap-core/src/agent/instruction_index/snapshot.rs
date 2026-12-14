//! 요청 경계 감지 스냅샷. 마지막에 확인한 파일 행(경로·크기·수정 시각·해시)을 담는다.
//! 변경 감지는 이 스냅샷과 지금 스캔 결과를 비교하고, 로직은 `detect`가 맡음.

use crate::agent::instruction_index::content_hash::content_hash;
use crate::agent::instruction_index::types::IndexEntry;
use crate::consts::instruction_index::limits::SNAPSHOT_MAX_ENTRIES;

/// 한 파일의 확인 기록. 경로·메타데이터에 내용 해시를 더한 행.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapshotRow {
    /// 스캔 행(경로·크기·수정 시각).
    pub entry: IndexEntry,

    /// 마지막 확인 때의 내용 해시. 해시를 못 읽은 파일은 없음.
    pub hash: Option<u64>,
}

/// 요청 경계에서 마지막에 확인한 지시 파일 기록.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Snapshot {
    rows: Vec<SnapshotRow>,
}

impl Snapshot {
    /// 빈 스냅샷. 첫 확인 전 상태.
    pub fn new() -> Self {
        Self::default()
    }

    /// 스캔 결과를 받아 스냅샷을 새로 만듦. 상한을 넘는분은 싣지 않음.
    #[must_use]
    pub fn from_scan(entries: &[IndexEntry]) -> Self {
        let rows = entries
            .iter()
            .take(SNAPSHOT_MAX_ENTRIES)
            .map(|entry| SnapshotRow {
                hash: content_hash(&entry.path),
                entry: entry.clone(),
            })
            .collect();
        Self { rows }
    }

    /// 확인한 행 목록.
    #[must_use]
    pub fn rows(&self) -> &[SnapshotRow] {
        &self.rows
    }

    /// 경로로 한 행을 찾음.
    #[must_use]
    pub fn row_for(&self, path: &std::path::Path) -> Option<&SnapshotRow> {
        self.rows.iter().find(|row| row.entry.path == path)
    }
}
