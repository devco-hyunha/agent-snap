//! 실시간 감사 기록 한 줄을 json 문자열로 만드는 자리.
//! 단계·종류·도구·상태 칸을 정해진 이름으로 싣고, 없는 칸은 싣지 않음.

use std::collections::BTreeMap;

use crate::consts::monitor::AUDIT_FIELD_STATE;
use crate::consts::monitor::AUDIT_FIELD_STEP;
use crate::consts::monitor::AUDIT_FIELD_TOOL;
use crate::server::audit::types::AuditLine;

/// 감사 한 줄의 종류 식별자 이름.
const AUDIT_KIND_FIELD: &str = "kind";

/// 감사 한 줄을 json 문자열로 바꿈. 만들기 실패는 빈 문자열.
#[must_use]
pub fn json_of(line: &AuditLine) -> String {
    let mut fields: BTreeMap<&str, serde_json::Value> = BTreeMap::new();
    fields.insert(AUDIT_FIELD_STEP, serde_json::json!(line.step));
    fields.insert(AUDIT_KIND_FIELD, serde_json::json!(line.kind));
    if let Some(tool) = &line.tool {
        fields.insert(AUDIT_FIELD_TOOL, serde_json::json!(tool));
    }
    if let Some(state) = &line.state {
        fields.insert(AUDIT_FIELD_STATE, serde_json::json!(state));
    }
    serde_json::to_string(&fields).unwrap_or_default()
}
