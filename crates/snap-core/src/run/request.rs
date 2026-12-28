//! 단발 실행 루프 입력 조립. 과제 원문과 규범 본문으로 `LoopRequest`를 만듦.
//! 프로젝트 규칙은 읽기 결과를 채워 넣는 순서를 지킴.

use std::path::Path;

use crate::agent::LoopRequest;
use crate::agent::read_project_rules;
use crate::locale::agent::SYSTEM_NORMS;
use crate::run::context_layers::load_context_supplement;

/// 과제 원문·작업 폴더로 루프 입력을 만듦.
/// 규범 본문(`SYSTEM_NORMS`)을 쓰고, 프로젝트 규칙과 선택 컨텍스트(메모리·지시 색인)를 읽어 채움.
#[must_use]
pub fn build_request(task: &str, working_dir: &Path) -> LoopRequest {
    let mut request = LoopRequest::new("", task, SYSTEM_NORMS, working_dir);
    let read = read_project_rules(working_dir);
    request.fill_project_rules(&read);
    request.set_context_supplement(load_context_supplement(working_dir));
    request
}
