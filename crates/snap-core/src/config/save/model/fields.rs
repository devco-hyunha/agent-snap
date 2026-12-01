//! 모델 저장 칸 조립. 추가가 만드는 칸과 수정이 바꿀 칸을 묶음.
//! 저장 조작(`ops`)은 CST 항목 찾기·붙이기만 맡고, 이 파일은 칸 이름·기본값 규칙만 맡음.

use jsonc_parser::cst::CstInputValue;

use crate::config::save::keys::CONTEXT_WINDOW_KEY;
use crate::config::save::keys::ID_KEY;
use crate::config::save::keys::NAME_KEY;
use crate::config::save::keys::REASONING_KEY;
use crate::config::save::keys::TOOL_CALL_FORM_KEY;
use crate::config::save::model::changes::ModelChanges;

/// 추가가 만드는 모델 칸. `context_window`가 없으면 칸을 만들지 않음.
pub(super) fn model_fields(
    name: &str,
    id: &str,
    context_window: Option<u64>,
) -> Vec<(String, CstInputValue)> {
    let mut fields = vec![
        (NAME_KEY.to_owned(), CstInputValue::from(name.trim())),
        (ID_KEY.to_owned(), CstInputValue::from(id.trim())),
    ];
    if let Some(window) = context_window {
        fields.push((CONTEXT_WINDOW_KEY.to_owned(), CstInputValue::from(window)));
    }
    fields
}

/// 수정이 바꿀 칸. `None`인 칸은 목록에 넣지 않음.
pub(super) fn change_fields(changes: &ModelChanges) -> Vec<(String, CstInputValue)> {
    let mut fields = Vec::new();
    if let Some(id) = &changes.id {
        fields.push((ID_KEY.to_owned(), CstInputValue::from(id.trim())));
    }
    if let Some(window) = changes.context_window {
        fields.push((CONTEXT_WINDOW_KEY.to_owned(), CstInputValue::from(window)));
    }
    if let Some(reasoning) = &changes.reasoning {
        fields.push((
            REASONING_KEY.to_owned(),
            CstInputValue::from(reasoning.trim()),
        ));
    }
    if let Some(form) = &changes.tool_call_form {
        fields.push((
            TOOL_CALL_FORM_KEY.to_owned(),
            CstInputValue::from(form.trim()),
        ));
    }
    fields
}
