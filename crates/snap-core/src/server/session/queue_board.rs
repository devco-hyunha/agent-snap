//! 중간 지시 큐 자리(queue-if-active). 세션 ID 단위로 지시를 쌓고 한도 검사로 받음.
//! 지시 라우트가 쌓고 턴 실행이 턴 끝에 앞부터 가져감. 만료 시각 규칙은 두지 않음.
//! 세션 지목 확인은 여기서 하지 않는다. 라우트가 `guard::check_scope`를 먼저 타므로
//! 새 세션 경로도 같은 정본을 타고, 한도 검사만 매 쌓음마다 같은 자리에 둔다.

use std::collections::VecDeque;
use std::sync::Mutex;

/// 세션별 중간 지시 큐 자리. 실행 중 쌓인 지시만 들고, 목록 자체는 이 파일이 맡음.
#[derive(Default)]
pub struct QueueBoard {
    /// 세션 ID→대기 지시 목록.
    queues: Mutex<Vec<(String, VecDeque<String>)>>,
}

impl QueueBoard {
    /// 빈 큐 자리.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 세션의 지시를 큐 끝에 쌓음. 쌓지 못한 이유를 `PushError`로 돌려줌.
    pub fn push(&self, session_id: &str, message: &str, depth: usize) -> Result<(), PushError> {
        let Ok(mut queues) = self.queues.lock() else {
            return Err(PushError::BoardLocked);
        };
        let Some(queue) = queue_row_mut(&mut queues, session_id) else {
            queues.push((session_id.to_owned(), VecDeque::new()));
            let Some(queue) = queue_row_mut(&mut queues, session_id) else {
                return Err(PushError::BoardLocked);
            };
            queue.push_back(message.to_owned());
            return Ok(());
        };
        if queue.len() >= depth {
            return Err(PushError::Full);
        }
        queue.push_back(message.to_owned());
        Ok(())
    }

    /// 세션에 쌓인 지시를 앞부터 가져옴. 큐가 비었거나 세션이 없으면 빈 목록.
    #[must_use]
    pub fn drain(&self, session_id: &str) -> Vec<String> {
        let Ok(mut queues) = self.queues.lock() else {
            return Vec::new();
        };
        let Some(queue) = queue_row_mut(&mut queues, session_id) else {
            return Vec::new();
        };
        queue.drain(..).collect()
    }

    /// 세션 큐의 해당 인덱스 지시를 새 메시지로 수정.
    pub fn update(&self, session_id: &str, index: usize, message: &str) -> Result<(), UpdateError> {
        let Ok(mut queues) = self.queues.lock() else {
            return Err(UpdateError::BoardLocked);
        };
        let Some(queue) = queue_row_mut(&mut queues, session_id) else {
            return Err(UpdateError::IndexOutOfRange);
        };
        match queue.get_mut(index) {
            Some(slot) => {
                *slot = message.to_owned();
                Ok(())
            }
            None => Err(UpdateError::IndexOutOfRange),
        }
    }

    /// 세션 큐의 해당 인덱스 지시를 빼고 빼낸 지시를 돌려줌.
    pub fn remove(&self, session_id: &str, index: usize) -> Result<String, RemoveError> {
        let Ok(mut queues) = self.queues.lock() else {
            return Err(RemoveError::BoardLocked);
        };
        let Some(queue) = queue_row_mut(&mut queues, session_id) else {
            return Err(RemoveError::IndexOutOfRange);
        };
        if index >= queue.len() {
            return Err(RemoveError::IndexOutOfRange);
        }
        queue.remove(index).ok_or(RemoveError::IndexOutOfRange)
    }

    /// 세션에 쌓인 지시 개수. 잠금 실패·세션 없음은 0으로 받음.
    #[must_use]
    pub fn depth_of(&self, session_id: &str) -> usize {
        let Ok(queues) = self.queues.lock() else {
            return 0;
        };
        queues
            .iter()
            .find(|(found, _)| found == session_id)
            .map_or(0, |(_, queue)| queue.len())
    }
}

/// 세션 ID에 맞는 큐 행을 빌림. 없으면 없음.
fn queue_row_mut<'a>(
    queues: &'a mut [(String, VecDeque<String>)],
    session_id: &str,
) -> Option<&'a mut VecDeque<String>> {
    queues
        .iter_mut()
        .find(|(found, _)| found == session_id)
        .map(|(_, queue)| queue)
}

/// 지시를 쌓지 못한 이유. 한도 초과와 잠금 실패를 섞지 않음.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PushError {
    /// 큐가 한도에 닿음.
    Full,

    /// 큐 자리의 잠금을 못 얻음. 한도 초과가 아님.
    BoardLocked,
}

/// 큐 지시를 수정하지 못한 이유.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateError {
    /// 지정한 인덱스가 큐에 없음.
    IndexOutOfRange,

    /// 큐 자리의 잠금을 못 얻음.
    BoardLocked,
}

/// 큐 지시를 빼내지 못한 이유.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoveError {
    /// 지정한 인덱스가 큐에 없음.
    IndexOutOfRange,

    /// 큐 자리의 잠금을 못 얻음.
    BoardLocked,
}
