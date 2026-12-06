//! `execute` 호출 기록 한곳 정본. 엔진 워커가 모아 준 호출을 `[execute][i/total]` 줄로 바꿈.
//!
//! 형식은 `[execute][i/total]`이고 요약은 200자로 잘라 남김.
//! 표시 자리는 요청 기록만. 대화형 화면에는 올리지 않음.
//!
//! 엔진 워커가 채운 호출 목록은 워커가 끝나면서 결과와 함께 나옴.
//! 그 목록을 이 도구가 기록 칸(`Mutex`)에 옮겨 담고, 요청 기록 재료로 `[execute]` 줄을 만듦.

use std::sync::Mutex;

use crate::consts::execute::EXECUTE_CALL_PREFIX;
use crate::consts::execute::EXECUTE_CALL_TOTAL_MARK;
use crate::consts::execute::EXECUTE_SUMMARY_MAX_CHARS;
use crate::locale::tools::TOOL_TRUNCATED_MARK;
use crate::tools::ToolOutcome;
use crate::tools::execute::engine::ScriptCall;
use crate::tools::truncate_outcome;

/// 스크립트 실행 안에서 쌓는 호출 기록. 엔진 워커가 모아 준 목록을 옮겨 담음.
///
/// 등록 목록이 도구 안 여러 스레드에 닿을 수 있어 잠금 칸(`Mutex`)으로 받음.
pub struct CallLog {
    /// 순서대로 쌓은 호출 목록.
    calls: Mutex<Vec<ScriptCall>>,
}

impl CallLog {
    /// 빈 기록.
    pub const fn new() -> Self {
        Self {
            calls: Mutex::new(Vec::new()),
        }
    }

    /// 엔진 워커가 모아 준 호출 목록을 기록에 옮김.
    pub fn append(&self, calls: &[ScriptCall]) {
        let Ok(mut stored) = self.calls.lock() else {
            return;
        };
        stored.extend(calls.iter().cloned());
    }

    /// 호출 하나를 기록함. 기록 재료 시험이 씀.
    pub fn push(&self, call: &ScriptCall) {
        let Ok(mut stored) = self.calls.lock() else {
            return;
        };
        stored.push(call.clone());
    }

    /// 쌓인 호출을 `[execute][i/total]` 형식 줄 목록으로 만듦. 합계는 쌓인 수.
    pub fn take_lines(&self) -> Vec<String> {
        let Ok(stored) = self.calls.lock() else {
            return Vec::new();
        };
        let total = stored.len();
        stored
            .iter()
            .enumerate()
            .map(|(index, call)| {
                let mark = format!(
                    "{EXECUTE_CALL_PREFIX}[{}{EXECUTE_CALL_TOTAL_MARK}{total}]",
                    index + 1
                );
                let summary = truncate_summary(&call.text);
                format!("{mark} {} {summary}", call.name)
            })
            .collect()
    }

    /// 기록을 비움. 같은 도구 객체를 다시 쓸 때 이전 호출을 넘기지 않음.
    pub fn clear(&self) {
        if let Ok(mut stored) = self.calls.lock() {
            stored.clear();
        }
    }
}

impl Default for CallLog {
    fn default() -> Self {
        Self::new()
    }
}

/// 결과 본문 글자를 200자 상한으로 자름. 잘림 표시는 한곳 정본 창구를 따름.
fn truncate_summary(text: &str) -> String {
    match truncate_outcome(text, EXECUTE_SUMMARY_MAX_CHARS) {
        ToolOutcome::Success { content } => content,
        ToolOutcome::Truncated {
            content,
            truncated_chars,
        } => format!("{content}\n{TOOL_TRUNCATED_MARK} {truncated_chars}"),
        ToolOutcome::Failure { reason } => reason,
    }
}
