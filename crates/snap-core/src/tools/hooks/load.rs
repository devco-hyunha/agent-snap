//! 훅 선언 읽기 창구. 루트가 읽은 AGENTS.md 원문에서 선언 목록을 뽑음.

use crate::agent::ProjectRulesRead;
use crate::tools::hooks::decl::HookDecl;
use crate::tools::hooks::decl_parse::parse_hooks;

/// AGENTS.md 읽기 결과에서 훅 선언 목록을 읽음. 파일 없음·읽기 실패는 빈 목록.
#[must_use]
pub fn hooks_from_rules(read: &ProjectRulesRead) -> Vec<HookDecl> {
    let ProjectRulesRead::Present { text } = read else {
        return Vec::new();
    };
    parse_hooks(text)
}
