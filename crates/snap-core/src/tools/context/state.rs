//! 도구 실행 컨텍스트 상태 전이 메서드.
//! 승인 표식·계획 모드·질문 기록 창구를 맡음.

use std::sync::atomic::Ordering;

use crate::consts::plan_mode::PlanMode;
use crate::monitor::StepMonitorContext;
use crate::tools::ToolDoneHook;
use crate::tools::ToolMoment;
use crate::tools::ToolNotice;

use super::fields::ToolContext;

/// 계획 모드 단계를 원자 칸에 담는 정수 값.
pub(super) const fn plan_mode_code(mode: PlanMode) -> u8 {
    mode as u8
}

/// 원자 칸의 정수 값을 계획 모드 단계로 되돌림. 알 수 없는 값은 일반 모드.
const fn plan_mode_of_code(code: u8) -> PlanMode {
    match code {
        1 => PlanMode::On,
        _ => PlanMode::Off,
    }
}

impl<'a> ToolContext<'a> {
    /// 승인 표식을 소비해 참이면 참을 돌려줌. 표식은 이 호출에서 사라짐.
    pub fn take_approval_mark(&self) -> bool {
        self.approval_mark.swap(false, Ordering::SeqCst)
    }

    /// 승인 표식을 참으로 세움. 확인 창구(콘솔)가 다음 호출 하나를 승인할 때 씀.
    pub fn set_approval_mark(&self) {
        self.approval_mark.store(true, Ordering::SeqCst);
    }

    /// 승인 표식을 제거함. 승인된 호출이 끝나면 다음 호출로 넘기지 않음.
    pub fn clear_approval_mark(&self) {
        self.approval_mark.store(false, Ordering::SeqCst);
    }

    /// 승인 표식이 살아 있는지만 봄.
    pub fn has_approval_mark(&self) -> bool {
        self.approval_mark.load(Ordering::SeqCst)
    }

    /// 훅 승인 표식을 소비해 참이면 참을 돌려줌. 표식은 이 훅 실행에서 사라짐.
    pub(crate) fn take_hook_approval_mark(&self) -> bool {
        self.hook_approval_mark.swap(false, Ordering::SeqCst)
    }

    /// 훅 승인 표식을 참으로 세움. 콘솔 승인이 다음 훅 실행 하나를 승인할 때 씀(콘솔 창구).
    pub fn set_hook_approval_mark(&self) {
        self.hook_approval_mark.store(true, Ordering::SeqCst);
    }

    /// 질문 하나를 배치 대기 목록에 기록함. `ask_user` 배치 창구가 씀.
    pub fn record_question(&self, question: impl Into<String>) {
        self.questions
            .record(crate::tools::ask_user::QuestionRecord::awaiting(question));
    }

    /// 질문 대기 목록 참조. 배치(비대화형) 기록 확인 창구.
    pub fn questions(&self) -> &crate::tools::ask_user::QuestionList {
        self.questions
    }

    /// 계획 모드 단계를 바꾸고 직전 단계를 돌려줌. 모드 진입·해제 창구.
    pub fn swap_plan_mode(&self, mode: PlanMode) -> PlanMode {
        plan_mode_of_code(self.plan_mode.swap(plan_mode_code(mode), Ordering::SeqCst))
    }

    /// 현재 계획 모드 단계를 봄.
    pub fn plan_mode(&self) -> PlanMode {
        plan_mode_of_code(self.plan_mode.load(Ordering::SeqCst))
    }

    /// 감시-교정 상태를 봄. 턴 조립이 담아 둔 손을 도구 왕복이 읽는 창구.
    #[must_use]
    pub fn monitor_state(&self) -> Option<&StepMonitorContext> {
        self.monitor_state.get()
    }

    /// 감시-교정 상태를 담음. 턴마다 한 번, 감시가 도는 모드일 때만 부름.
    /// 이미 담긴 턴 상태는 바꾸지 않음(첫 담기가 정본).
    pub fn set_monitor_state(&self, state: StepMonitorContext) {
        let _ = self.monitor_state.set(state);
    }

    /// 고른 시점의 알림 구독자를 하나 더함.
    /// 세팅하지 않으면 빈 채널이라 알림이 나가지 않음(기존 실행 동작 불변).
    pub fn add_tool_notice(&self, moment: ToolMoment, hook: ToolDoneHook) {
        self.tool_notice.add(moment, hook);
    }

    /// 도구 왕복 알림 채널. 도구를 쓰기 직전·끝난 직후에 이름을 알림.
    #[must_use]
    pub const fn tool_notice(&self) -> &ToolNotice {
        &self.tool_notice
    }

    /// 세션 식별자 기록(LSP 세션 풀 격리·아카이브 정리용).
    pub fn set_session_id(&self, id: impl Into<String>) {
        let _ = self.session_id.set(id.into());
    }

    /// 세션 식별자 조회(미설정 시 `"default"`).
    #[must_use]
    pub fn session_id(&self) -> &str {
        self.session_id.get().map_or("default", String::as_str)
    }
}
