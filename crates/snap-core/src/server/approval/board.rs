//! 대기 중인 승인 요청 목록 창구. 열쇠 발급·등록·결정·대기 목록 조회·만료 판정만 맡음.
//! 승인 판정·규칙 테이블·거부 변환 로직은 복사하지 않고 03 `tools/approval/` 정본만 부름.

use std::sync::Mutex;
use std::time::Duration;
use std::time::Instant;

use crate::server::approval::entry::Entry;
use crate::server::approval::entry::EntryState;
use crate::server::approval::request_notice::ApprovalRequestNotice;
use crate::tools::Approval;

/// 대기 중인 승인 요청 한 건의 열쇠. 클라이언트가 `POST` 결정에 그대로 실어 보냄.
pub type Key = String;

/// 대기 목록 한도. 이 수를 넘기면 새 요청을 받지 않고 거부.
const BOARD_LIMIT: usize = 64;

/// 대기 중인 승인 요청 목록 창구. 스레드 사이에서 공유되므로 잠금 칸으로 감쌈.
#[derive(Default)]
pub struct ApprovalBoard {
    /// 열쇠→대기 건. 등록 순서를 유지하기 위해 벡터로 보관.
    entries: Mutex<Vec<(Key, Entry)>>,

    /// 등록 성공 뒤 부를 알림 채널. 구독자가 없으면 아무것도 하지 않음.
    notice: ApprovalRequestNotice,
}

/// 결정 요청 실패 이유.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecideError {
    /// 열쇠에 맞는 대기 건이 없음.
    NotFound,

    /// 이미 결정이 확정된 요청. 먼저 확정된 승인 결과.
    AlreadyDecided(Approval),
}

/// 등록 요청 실패 이유.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegisterError {
    /// 잠금을 못 잡음. 다른 작업이 목록을 쓰고 있는 중.
    Locked,

    /// 대기 한도를 넘음. 새 요청을 받지 않음.
    LimitExceeded,
}

impl ApprovalBoard {
    /// 빈 대기 목록.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 승인 요청을 등록하고 열쇠를 받음. 이 건은 지정한 세션에 속함.
    /// 대기 한도를 넘으면 `Err(LimitExceeded)`.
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
        self.sweep(&mut entries);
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
            },
        ));
        drop(entries);
        self.notice.notify(&key, description);
        Ok(key)
    }

    /// 알림 채널 창구. 확인 요청이 올라갔음을 알릴 구독자는 호출부가 달음.
    #[must_use]
    pub const fn notice(&self) -> &ApprovalRequestNotice {
        &self.notice
    }

    /// 열쇠에 맞는 대기 건에 결정을 정함. 없으면 `Err(NotFound)`, 이미 확정됐으면 `Err(AlreadyDecided)`.
    pub fn decide(&self, key: &str, approval: Approval) -> Result<Approval, DecideError> {
        let Ok(mut entries) = self.entries.lock() else {
            return Err(DecideError::NotFound);
        };
        self.sweep(&mut entries);
        let Some((_, entry)) = entries.iter_mut().find(|(found, _)| found == key) else {
            return Err(DecideError::NotFound);
        };
        if let EntryState::Decided(given) = entry.state {
            return Err(DecideError::AlreadyDecided(given));
        }
        entry.state = EntryState::Decided(approval);
        Ok(approval)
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

    /// 열쇠에 맞는 대기 건이 속한 세션 ID. 없으면 없음. 결정 이벤트를 라이브 보드에 푸시할 때 씀.
    #[must_use]
    pub fn session_of(&self, key: &str) -> Option<String> {
        let entries = self.entries.lock().ok()?;
        entries
            .iter()
            .find(|(found, _)| found == key)
            .map(|(_, entry)| entry.session_id.clone())
    }

    /// 현재 대기 중인(미결정·미만료) 목록. 전 세션을 싣고 클라이언트에 통보할 때 씀.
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

    /// 지정한 세션의 대기 중(미결정·미만료) 첫 건의 열쇠. 등록 순서 그대로 첫 번째 건을 고름.
    /// 다른 세션의 건은 고르지 않음. 그 세션에 대기 건이 없으면 없음.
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

    /// 지정한 세션에서 가장 나중에 확정된 건의 열쇠와 그 결과. 그 세션에 건이 하나도 없으면 없음.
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

    /// 만료된 대기 건을 거부로 확정함. 잠금은 호출부가 잡은 상태.
    fn sweep(&self, entries: &mut Vec<(Key, Entry)>) {
        for (_, entry) in entries.iter_mut() {
            if entry.is_expired() {
                entry.state = EntryState::Decided(Approval::Expired);
            }
        }
        // 한도를 넘겨 쌓인 오래된 완료·만료 항목만 정리해 영구 포화를 막음.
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
}

/// 새 등록 전 한도에 닿았으면 가장 오래된 완료·만료 항목을 제거해 자리를 비움.
fn evict_decided_for_capacity(entries: &mut Vec<(Key, Entry)>) {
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

/// 새 열쇠. 세션 ID와 같은 나초+카운터 조립을 재사용해 겹치지 않게 함(결: 구별 접두 없음).
fn new_key() -> Key {
    crate::session::new_session_id()
}
