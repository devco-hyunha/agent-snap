//! 승인 대기 보드 읽기 전용 조회 메서드 모음.

use crate::server::approval::board::ApprovalBoard;
use crate::server::approval::board::Key;
use crate::server::approval::entry::EntryState;
use crate::tools::Approval;

impl ApprovalBoard {
    /// 열쇠에 해당하는 `(session_id, description)` 요약을 조회.
    #[must_use]
    pub fn entry_info(&self, key: &str) -> Option<(String, String)> {
        let entries = self.entries.lock().ok()?;
        entries
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, e)| (e.session_id.clone(), e.description.clone()))
    }

    /// 열쇠에 맞는 대기 건의 현재 상태. 없으면 없음.
    #[must_use]
    pub fn state_of(&self, key: &str) -> Option<EntryState> {
        let entries = self.entries.lock().ok()?;
        entries
            .iter()
            .find(|(found, _)| found == key)
            .map(|(_, entry)| entry.state.clone())
    }

    /// 열쇠에 맞는 대기 건이 속한 세션 ID. 없으면 없음.
    #[must_use]
    pub fn session_of(&self, key: &str) -> Option<String> {
        let entries = self.entries.lock().ok()?;
        entries
            .iter()
            .find(|(found, _)| found == key)
            .map(|(_, entry)| entry.session_id.clone())
    }

    /// 현재 대기 중인(미결정·미만료) 목록.
    #[must_use]
    pub fn pending(&self) -> Vec<(Key, String)> {
        let Ok(entries) = self.entries.lock() else {
            return Vec::new();
        };
        entries
            .iter()
            .filter(|(_, entry)| entry.is_pending())
            .map(|(key, entry)| (key.clone(), entry.description.clone()))
            .collect()
    }

    /// 지정한 세션의 대기 중 첫 건의 열쇠.
    #[must_use]
    pub fn first_pending_of(&self, session_id: &str) -> Option<Key> {
        let Ok(entries) = self.entries.lock() else {
            return None;
        };
        entries
            .iter()
            .find(|(_, entry)| entry.is_pending() && entry.session_id == session_id)
            .map(|(key, _)| key.clone())
    }

    /// 지정한 세션에서 가장 나중에 확정된 건의 열쇠와 결과.
    #[must_use]
    pub fn last_decided_of(&self, session_id: &str) -> Option<(Key, Approval)> {
        let Ok(entries) = self.entries.lock() else {
            return None;
        };
        entries
            .iter()
            .filter(|(_, entry)| entry.session_id == session_id)
            .rev()
            .find_map(|(key, entry)| match entry.state {
                EntryState::Decided(given) => Some((key.clone(), given)),
                EntryState::Waiting => None,
            })
    }
}
