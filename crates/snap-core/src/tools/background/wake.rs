//! 백그라운드 점검 실행 경로. 점검 시각 도달 시 세션을 재확인하고 판단을 목록에 반영함.
//! 시각 계산은 `tick`, 재확인 읽기는 `probe`, 판단은 `check`가 맡고, 이 파일은 연결만 맡음.
//! wake는 에이전트 턴과 대응하며, 종료 확인이 있을 때만 즉시 발생(순수 폴링 금지).

use crate::tools::ToolContext;
use crate::tools::background::check::judge;
use crate::tools::background::list::EntryUpdate;
use crate::tools::background::probe::ProbeSession;
use crate::tools::background::probe::read_session;
use crate::tools::background::tick::next_check_seconds;

/// 점검 시각에 도달한 항목을 모두 재확인함.
///
/// 종료 확인에는 `on_wake`를 즉시 부르고(에이전트 턴과 대응), 판단은 목록 갱신으로 반영함.
/// 재확인할 세션이 없으면 상태만 유지함.
pub fn run_checks(context: &ToolContext<'_>, mut on_wake: impl FnMut(&str)) {
    let interval = context.config.agent.wake_interval_seconds;
    let now = context.clock.now_seconds();
    for (index, _check_at) in context.background.due_indexes(now) {
        let entries = context.background.snapshot();
        let Some(entry) = entries.get(index) else {
            continue;
        };
        let reading = context
            .background
            .with_session_mut(index, |session| match session.as_mut() {
                Some(current) => {
                    let mut probe = ProbeSession::take(current);
                    let reading = read_session(&mut probe);
                    probe.put_back(current);
                    Some(reading)
                }
                None => None,
            })
            .flatten();
        let Some(reading) = reading else {
            continue;
        };
        let verdict = judge(entry, &reading);
        context.background.update_entry(
            index,
            EntryUpdate {
                state: verdict.state,
                reason: verdict.reason,
                check_at: next_check_seconds(now, interval),
                output_chars: entry.last_output_chars + verdict.output.chars().count(),
            },
        );
        if verdict.should_wake
            && let Some(text) = verdict.result_text
        {
            on_wake(&text);
        }
    }
}
