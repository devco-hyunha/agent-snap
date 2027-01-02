//! 대기 중인 승인 요청 목록 창구. 등록·결정 상태 변경만 맡고 조회·정리는 하위 모듈에 위임.

use std::sync::Mutex;
use std::time::Duration;
use std::time::Instant;

use crate::server::approval::board_housekeeping::evict_decided_for_capacity;
use crate::server::approval::board_housekeeping::new_key;
use crate::server::approval::board_housekeeping::sweep_entries;
pub use crate::server::approval::board_types::DecideError;
pub use crate::server::approval::board_types::Key;
pub use crate::server::approval::board_types::RegisterError;
use crate::server::approval::entry::Entry;
use crate::server::approval::entry::EntryState;
use crate::server::approval::request_notice::ApprovalRequestNotice;
use crate::tools::Approval;

/// 대기 목록 한도. 이 수를 넘기면 새 요청을 받지 않고 거부.
pub(super) const BOARD_LIMIT: usize = 64;

/// 대기 중인 승인 요청 목록 창구.
#[derive(Default)]
pub struct ApprovalBoard {
    pub(super) entries: Mutex<Vec<(Key, Entry)>>,
    notice: ApprovalRequestNotice,
}

impl ApprovalBoard {
    /// 빈 대기 목록.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 승인 요청을 등록하고 열쇠를 받음.
    pub fn try_register(
        &self,
        session_id: &str,
        description: &str,
        deadline: Duration,
    ) -> Result<Key, RegisterError> {
        let key = new_key();
        let Ok(mut entries) = self.entries.lock() else {
            return Err(RegisterError::Locked);
        };
        sweep_entries(&mut entries);
        evict_decided_for_capacity(&mut entries);
        if entries.len() >= BOARD_LIMIT {
            return Err(RegisterError::LimitExceeded);
        }
        entries.push((
            key.clone(),
            Entry {
                session_id: session_id.to_owned(),
                description: description.to_owned(),
                expires_at: Instant::now() + deadline,
                state: EntryState::Waiting,
                note: None,
            },
        ));
        drop(entries);
        self.notice.notify(&key, description);
        Ok(key)
    }

    /// 알림 채널 창구.
    #[must_use]
    pub const fn notice(&self) -> &ApprovalRequestNotice {
        &self.notice
    }

    /// 열쇠에 맞는 대기 건에 결정을 정함.
    pub fn decide(&self, key: &str, approval: Approval) -> Result<Approval, DecideError> {
        self.decide_with_note(key, approval, None)
    }

    /// 열쇠에 맞는 대기 건에 결정과 회신 메모를 함께 저장.
    pub fn decide_with_note(
        &self,
        key: &str,
        approval: Approval,
        note: Option<String>,
    ) -> Result<Approval, DecideError> {
        let Ok(mut entries) = self.entries.lock() else {
            return Err(DecideError::NotFound);
        };
        sweep_entries(&mut entries);
        let Some((_, entry)) = entries.iter_mut().find(|(found, _)| found == key) else {
            return Err(DecideError::NotFound);
        };
        if let EntryState::Decided(given) = entry.state {
            return Err(DecideError::AlreadyDecided(given));
        }
        entry.state = EntryState::Decided(approval);
        entry.note = note;
        Ok(approval)
    }

    /// 결정된 건에 저장된 사용자 회신 메모 조회.
    #[must_use]
    pub fn note_of(&self, key: &str) -> Option<String> {
        let Ok(entries) = self.entries.lock() else {
            return None;
        };
        entries
            .iter()
            .find(|(found, _)| found == key)
            .and_then(|(_, entry)| entry.note.clone())
    }
}
