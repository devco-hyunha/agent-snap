//! 실행 중 쌓인 실시간 이벤트를 세션별로 보관하는 자리.
//! 연결이 새로 와도 같은 흐름을 이어서 읽게 하므로 한도·커서 계산만 맡음.
//! 이벤트 계약(이름·칸)은 `live_contract`가 맡음.

use std::collections::VecDeque;
use std::sync::Mutex;

use crate::consts::server::LIVE_STREAM_FIRST_AFTER;
use crate::consts::server::LIVE_STREAM_LIST_CAPACITY;
use crate::server::stream::live_contract::LiveEvent;

/// 실행 중 쌓인 이벤트를 세션별로 보관하는 자리. 연결이 새로 와도 같은 흐름을 이어서 읽음.
#[derive(Debug, Default)]
pub struct LiveBoard {
    /// 세션 ID별 쌓인 이벤트 목록.
    rows: Mutex<Vec<(String, SessionRows)>>,
}

/// 한 세션의 쌓인 자리. 가장 오래 버린 뒤의 번호를 같이 들고 있어 목록 앞 번호를 알 수 있음.
#[derive(Debug, Default)]
struct SessionRows {
    /// 쌓인 이벤트 목록. 들어온 순서 그대로.
    events: VecDeque<LiveEvent>,

    /// 목록 맨 앞 이벤트의 `after` 번호. 아직 아무것도 쌓지 않았으면 시작 번호.
    first_after: u64,
}

impl SessionRows {
    /// 이벤트 하나로 채운 쌓인 자리.
    #[must_use]
    fn from_event(event: LiveEvent) -> Self {
        Self {
            events: VecDeque::from([event]),
            first_after: LIVE_STREAM_FIRST_AFTER,
        }
    }

    /// 가장 오래 버린 뒤의 `after` 번호. 한도 초과분은 이미 나갔으므로 이 번호부터 다시 세지 않음.
    #[must_use]
    const fn first_after(&self) -> u64 {
        self.first_after
    }

    /// 쌓인 이벤트 사본.
    #[must_use]
    fn events(&self) -> Vec<LiveEvent> {
        self.events.iter().cloned().collect()
    }

    /// 이벤트 하나를 뒤에 붙임. 한도를 넘기면 가장 오래된 것부터 버리고 앞 번호를 옮김.
    fn push(&mut self, event: LiveEvent) {
        self.events.push_back(event);
        while self.events.len() > LIVE_STREAM_LIST_CAPACITY {
            if self.events.pop_front().is_some() {
                self.first_after = self.first_after.saturating_add(1);
            }
        }
    }
}

impl LiveBoard {
    /// 빈 보관 자리.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 세션에 이벤트 하나를 쌓음. 한도를 넘기면 가장 오래된 것부터 버림.
    pub fn push(&self, session_id: &str, event: LiveEvent) {
        let Ok(mut rows) = self.rows.lock() else {
            return;
        };
        let Some((_, session)) = rows.iter_mut().find(|(found, _)| found == session_id) else {
            rows.push((session_id.to_owned(), SessionRows::from_event(event)));
            return;
        };
        session.push(event);
    }

    /// 세션에 쌓인 이벤트 목록 사본. 세션이 없으면 빈 목록.
    #[must_use]
    pub fn snapshot(&self, session_id: &str) -> Vec<LiveEvent> {
        let Ok(rows) = self.rows.lock() else {
            return Vec::new();
        };
        rows.iter()
            .find(|(found, _)| found == session_id)
            .map_or_else(Vec::new, |(_, session)| session.events())
    }

    /// 세션의 쌓인 목록과 그 앞 `after` 번호를 함께 받음. 재연결 커서 계산에 씀.
    /// 세션이 없으면 시작 번호와 빈 목록.
    #[must_use]
    pub fn rows_of(&self, session_id: &str) -> (u64, Vec<LiveEvent>) {
        let Ok(rows) = self.rows.lock() else {
            return (LIVE_STREAM_FIRST_AFTER, Vec::new());
        };
        match rows.iter().find(|(found, _)| found == session_id) {
            Some((_, session)) => (session.first_after(), session.events()),
            None => (LIVE_STREAM_FIRST_AFTER, Vec::new()),
        }
    }
}
