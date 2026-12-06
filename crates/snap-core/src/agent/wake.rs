//! 루프 왕복 사이 점검 창구. 점검 시각 도달 시 wake 결과를 기록에 쌓음.
//! 점검 실행은 `tools::background::wake::run_checks`가 맡고, 이 파일은 루프 연결만 맡음.

use crate::agent::record::MessageRecord;
use crate::locale::run::WAKE_CHECK_MARK;
use crate::tools::ToolContext;
use crate::tools::background::wake::run_checks;

/// 점검 시각 도달 항목을 확인하고, 종료 확인이 있으면 기록에 결과 한 줄을 쌓음.
/// 쌓인 줄 수를 돌려줌(0이면 wake 없이 점검만 진행).
pub fn tick(record: &mut MessageRecord, context: &ToolContext<'_>) -> usize {
    let mut lines = Vec::new();
    run_checks(context, |text| lines.push(text.to_owned()));
    for line in &lines {
        record.push_text_tool_result(&format!("{WAKE_CHECK_MARK}: {line}"));
    }
    lines.len()
}
