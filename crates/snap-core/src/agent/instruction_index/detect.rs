//! 요청 경계 변경 감지. 스냅샷과 지금 스캔 결과를 비교해 바뀐 파일만 가림.
//! 감지 기준은 수정 시각(빠른 확인)과 내용 해시(확정) 병용 — 리서치 04-2 질문 4 관행.

use crate::agent::instruction_index::content_hash::content_hash;
use crate::agent::instruction_index::snapshot::Snapshot;
use crate::agent::instruction_index::types::ChangeKind;
use crate::agent::instruction_index::types::IndexChange;
use crate::agent::instruction_index::types::IndexEntry;

/// 스냅샷과 지금 스캔을 비교해 변경 목록을 만듦. 스냅샷은 바꾸지 않음.
#[must_use]
pub fn detect_changes(snapshot: &Snapshot, current: &[IndexEntry]) -> Vec<IndexChange> {
    let mut changes = Vec::new();
    for entry in current {
        match snapshot.row_for(&entry.path) {
            None => changes.push(IndexChange {
                path: entry.path.clone(),
                kind: ChangeKind::Added,
            }),
            Some(row) => {
                let kind = change_of(entry, row.entry.bytes, row.entry.modified, row.hash);
                if let Some(kind) = kind {
                    changes.push(IndexChange {
                        path: entry.path.clone(),
                        kind,
                    });
                }
            }
        }
    }
    for row in snapshot.rows() {
        let still_there = current.iter().any(|entry| entry.path == row.entry.path);
        if !still_there {
            changes.push(IndexChange {
                path: row.entry.path.clone(),
                kind: ChangeKind::Removed,
            });
        }
    }
    changes
}

/// 한 행의 변경 판정. 수정 시각이 다르면 해시로 확정하고, 같으면 변화 없음.
/// 해시를 못 읽으면 수정 시각 변화만으로도 변경으로 봄(타임스탬프 세분도 사각지대 방지).
fn change_of(
    entry: &IndexEntry,
    old_bytes: u64,
    old_modified: std::time::SystemTime,
    old_hash: Option<u64>,
) -> Option<ChangeKind> {
    let size_changed = entry.bytes != old_bytes;
    let time_changed = entry.modified != old_modified;
    if !size_changed && !time_changed {
        return None;
    }
    // 크기·시각 중 하나라도 바뀌면 해시로 확정한다. 해시가 같으면 우연의 일치로 보고
    // 변경으로 남긴다(보수적: 놓치기보다 다시 읽는 쪽이 안전).
    if let (Some(old), Some(now)) = (old_hash, content_hash(&entry.path)) {
        if old != now {
            return Some(ChangeKind::Modified);
        }
        // 해시가 같은데 시각만 바뀌면 다시 쓰기만 일어난 것. 변경으로 보지 않음.
        return None;
    }
    Some(ChangeKind::Modified)
}
