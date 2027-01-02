//! 감시 배선 상수. 프로덕션 경로(델타 훅·스텝 경로)가 감시 태스크로 넘기는 감시체 조합을 정함.
//! 새 감시 규칙이 아니라 배선 조립만 맡음. 규칙별 켜기는 설정 값으로 받음.

use crate::config::MonitorRuleSettings;
use crate::monitor::CompositeMonitor;
use crate::monitor::LanguageDriftMonitor;
use crate::monitor::LanguageMixedMonitor;
use crate::monitor::RepetitionMonitor;
use crate::monitor::ToolRepeatMonitor;

/// 청크 감시 조합을 만듦. 언어 혼합→언어 이탈→글자 반복 순서로 부름.
/// 켜진 규칙만 조합에 넣고, 꺼진 규칙은 건너뜀.
#[must_use]
pub fn chunk_monitor_set(rules: &MonitorRuleSettings) -> CompositeMonitor {
    let mut monitor = CompositeMonitor::new();
    if rules.language_mix {
        monitor.push(LanguageMixedMonitor);
    }
    if rules.language_drift {
        monitor.push(LanguageDriftMonitor);
    }
    if rules.repetition {
        monitor.push(RepetitionMonitor::default());
    }
    monitor
}

/// 스텝 감시 조합을 만듦. 도구 호출 반복 감시체로 시작함(다른 스텝 감시체는 여기에 이어 붙임).
/// 도구 반복이 꺼져 있으면 빈 조합.
#[must_use]
pub fn step_monitor_set(rules: &MonitorRuleSettings) -> CompositeMonitor {
    let mut monitor = CompositeMonitor::new();
    if rules.tool_repeat {
        monitor.push(ToolRepeatMonitor::default());
    }
    monitor
}
