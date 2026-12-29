//! 승인 대기 보드의 만료 정리·용량 확보·열쇠 발급 헬퍼.

use crate::server::approval::board::BOARD_LIMIT;
use crate::server::approval::board::Key;
use crate::server::approval::entry::Entry;
use crate::server::approval::entry::EntryState;
use crate::tools::Approval;

/// 만료된 대기 건을 거부로 확정하고 한도 초과 완료 항목을 정리.
pub(super) fn sweep_entries(entries: &mut Vec<(Key, Entry)>) {
    for (_, entry) in entries.iter_mut() {
        if entry.is_expired() {
            entry.state = EntryState::Decided(Approval::Expired);
        }
    }
    while entries.len() > BOARD_LIMIT {
        let Some(idx) = entries
            .iter()
            .position(|(_, entry)| matches!(entry.state, EntryState::Decided(_)))
        else {
            break;
        };
        entries.remove(idx);
    }
}

/// 새 등록 전 한도에 닿았으면 가장 오래된 완료·만료 항목을 제거해 자리를 비움.
pub(super) fn evict_decided_for_capacity(entries: &mut Vec<(Key, Entry)>) {
    while entries.len() >= BOARD_LIMIT {
        let Some(idx) = entries
            .iter()
            .position(|(_, entry)| matches!(entry.state, EntryState::Decided(_)))
        else {
            break;
        };
        entries.remove(idx);
    }
}

/// 새 열쇠 발급. 세션 ID와 같은 조립을 재사용해 겹치지 않게 함.
pub(super) fn new_key() -> Key {
    crate::session::new_session_id()
}
