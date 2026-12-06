//! 목록 상태 갱신 창구. 상태 표시·점검 갱신·세션 재확인 열람을 맡음.

use crate::tools::background::list::BackgroundList;
use crate::tools::background::list::EntryUpdate;
use crate::tools::background::state::BackgroundState;
use crate::tools::background::state::TransitionReason;
use crate::tools::spawn::Spawned;

impl BackgroundList {
    /// 인덱스의 항목 상태를 바꿈. 되살림(`실행 중`)과 종료 표시 둘만 부름.
    pub fn set_state(&self, index: usize, state: BackgroundState, reason: TransitionReason) {
        let Ok(mut rows) = self.rows.lock() else {
            return;
        };
        let Some(row) = rows.get_mut(index) else {
            return;
        };
        let Some(entry) = row.entry.as_mut() else {
            return;
        };
        entry.state = state;
        entry.reason = reason;
    }

    /// 인덱스의 세션을 빌려 씀. 재확인(읽기) 창구가 잠금 안에서 부름.
    /// 잠금이 풀린 경우와 인덱스가 없으면 없음.
    pub(crate) fn with_session_mut<T>(
        &self,
        index: usize,
        probe: impl FnOnce(&mut Option<Spawned>) -> T,
    ) -> Option<T> {
        let mut rows = self.rows.lock().ok()?;
        let row = rows.get_mut(index)?;
        let mut session = row.session.take();
        let outcome = probe(&mut session);
        row.session = session;
        Some(outcome)
    }

    /// 인덱스의 항목 갱신. 상태·이유·출력 기준·다음 점검 시각을 한곳에서 바꿈.
    pub fn update_entry(&self, index: usize, update: EntryUpdate) {
        let Ok(mut rows) = self.rows.lock() else {
            return;
        };
        let Some(row) = rows.get_mut(index) else {
            return;
        };
        let Some(entry) = row.entry.as_mut() else {
            return;
        };
        entry.state = update.state;
        entry.reason = update.reason;
        entry.check_at = update.check_at;
        entry.mark_grown(update.output_chars);
    }
}
