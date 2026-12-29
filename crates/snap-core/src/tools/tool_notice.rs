//! 도구 왕복 알림 채널. 도구를 쓰기 직전과 실행이 끝난 직후에 이름을 알리고,
//! 구독자가 없으면 아무것도 하지 않음.
//! 감시 관행 계승: 알림은 표시·실행 경로를 막지 않는다(보내지 못해도 도구는 계속 돈다).
//! 델타 표시 훅은 도구 호출 조각을 싣지 않으므로(본문·생각 증가만 넘김) 도구 이벤트는 이 채널이 정본.

use std::sync::Arc;
use std::sync::Mutex;

use crate::tools::tool_notice_detail::ToolDetailHook;
use crate::tools::tool_notice_detail::ToolNoticeDetail;

/// 도구 실행 알림 구독자 하나. 도구가 쓴 이름 하나를 받음.
pub type ToolDoneHook = Arc<dyn Fn(&str) + Send + Sync>;

/// 알림 시점 둘. 도구를 쓰기 직전과 실행이 끝난 직후.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolMoment {
    /// 도구를 쓰기 직전.
    Before,

    /// 도구 실행이 끝난 직후.
    After,
}

/// 도구 왕복 알림 채널. 구독자는 턴 조립부가 담고, 알림은 시점별로 도구마다 한 번.
#[derive(Default)]
pub struct ToolNotice {
    /// 시점별 구독자 목록. 빈 목록이면 알림을 보내지 않음.
    rows: Mutex<Vec<(ToolMoment, Vec<ToolDoneHook>)>>,

    /// 시점별 상세 알림 구독자 목록.
    detail_rows: Mutex<Vec<(ToolMoment, Vec<ToolDetailHook>)>>,
}

impl ToolNotice {
    /// 빈 알림 채널.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// 고른 시점의 알림 구독자를 하나 더함. 잠금 실패는 무시함.
    pub fn add(&self, moment: ToolMoment, hook: ToolDoneHook) {
        let Ok(mut rows) = self.rows.lock() else {
            return;
        };
        let Some(row) = rows.iter_mut().find(|(found, _)| *found == moment) else {
            rows.push((moment, Vec::from([hook])));
            return;
        };
        row.1.push(hook);
    }

    /// 고른 시점의 구독자에게 도구 이름을 알림. 잠금 실패는 무시하고 계속 감.
    pub fn notify(&self, moment: ToolMoment, name: &str) {
        let Ok(rows) = self.rows.lock() else {
            return;
        };
        let Some((_, hooks)) = rows.iter().find(|(found, _)| *found == moment) else {
            return;
        };
        for hook in hooks.iter() {
            hook(name);
        }
    }

    /// 고른 시점의 상세 알림 구독자를 더함.
    pub fn add_detail(&self, moment: ToolMoment, hook: ToolDetailHook) {
        let Ok(mut rows) = self.detail_rows.lock() else {
            return;
        };
        if let Some(row) = rows.iter_mut().find(|(found, _)| *found == moment) {
            row.1.push(hook);
        } else {
            rows.push((moment, vec![hook]));
        }
    }

    /// 고른 시점의 상세 구독자에게 도구 실행 상세 정보를 알림.
    pub fn notify_detail(&self, moment: ToolMoment, detail: &ToolNoticeDetail) {
        let Ok(rows) = self.detail_rows.lock() else {
            return;
        };
        if let Some((_, hooks)) = rows.iter().find(|(found, _)| *found == moment) {
            for hook in hooks.iter() {
                hook(detail);
            }
        }
    }
}
