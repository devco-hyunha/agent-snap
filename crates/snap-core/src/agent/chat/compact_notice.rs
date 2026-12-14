//! /compact 압축 알림 문구 조립. 잘라내기·요약·재주입·실패 알림을 로케일 키로 만듦.

use crate::agent::chat::compact_connect::CompactConnectFailure;
use crate::agent::chat::compact_connect::CompactConnectOutcome;
use crate::agent::chat::notice::fill;
use crate::locale::chat::CHAT_COMPACT_FAILED;
use crate::locale::chat::CHAT_COMPACT_PRUNED;
use crate::locale::compact::COMPACT_BACKOFF;
use crate::locale::compact::COMPACT_NOTHING_TO_DO;
use crate::locale::compact::COMPACT_REFUSED;
use crate::locale::compact::COMPACT_RULES_REINJECTED;
use crate::locale::compact::COMPACT_SUMMARIZED;
use crate::locale::compact::COMPACT_TEMPLATE_MISSING;

/// `/compact` 압축 실패 표시 문구 목록. 실패 이유를 로케일 키 문구로 바꿔 실패 문구에 실음.
#[must_use]
pub fn compact_failure_notices(failure: &CompactConnectFailure) -> Vec<String> {
    let reason = compact_failure_reason(failure);
    vec![fill(CHAT_COMPACT_FAILED, &[reason])]
}

/// `/compact` 압축 실패 이유 문구. 이유 종류마다 로케일 키가 하나씩 있음(즉석 문자열 없음).
#[must_use]
pub fn compact_failure_reason(failure: &CompactConnectFailure) -> &'static str {
    match failure {
        CompactConnectFailure::NothingToDo => COMPACT_NOTHING_TO_DO,
        CompactConnectFailure::Backoff => COMPACT_BACKOFF,
        CompactConnectFailure::SummaryInvalid => COMPACT_TEMPLATE_MISSING,
        CompactConnectFailure::StillOver => COMPACT_REFUSED,
    }
}

/// `/compact` 압축 성공 알림 문구 목록(결정 71: 압축 이벤트를 사용자에게 알림).
/// 잘라내기·요약·재주입 알림을 순서대로 담고, 문구는 전부 로케일 키만 씀.
#[must_use]
pub fn compact_notices(outcome: &CompactConnectOutcome) -> Vec<String> {
    let mut notices = Vec::new();
    if outcome.pruned > 0 {
        notices.push(fill(CHAT_COMPACT_PRUNED, &[&outcome.pruned.to_string()]));
    }
    if !outcome.outcome.summary.is_empty() {
        notices.push(COMPACT_SUMMARIZED.to_owned());
    }
    if outcome.reinjected {
        notices.push(COMPACT_RULES_REINJECTED.to_owned());
    }
    notices
}
