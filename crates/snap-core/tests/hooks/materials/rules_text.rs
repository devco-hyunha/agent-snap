//! 훅 시험의 선언 원문 조립 재료. 훅 선언 블록을 넣은 AGENTS.md 원문을 만듦.

/// 훅 선언 문법용 AGENTS.md 원문 하나를 조립.
#[must_use]
pub fn rules_text_with(block: &str) -> String {
    format!("프로젝트 지시 없음\n<!-- snap-hooks:begin -->\n{block}\n<!-- snap-hooks:end -->\n")
}

/// 훅 선언 블록에 스크립트 하나를 건 선언 원문 조립.
/// `script`는 JS 소스 원문, JSON 문자열로 인코딩해서 넣음.
#[allow(clippy::expect_used)]
#[must_use]
pub fn rules_text_with_script(event: &str, script: &str, timeout_seconds: u64) -> String {
    let script_json = serde_json::to_string(script).expect("script json");
    let block = format!(
        "[{{ \"event\": \"{event}\", \"hooks\": [{{ \"script\": {script_json}, \"timeout_seconds\": {timeout_seconds} }}] }}]"
    );
    rules_text_with(&block)
}

/// 이벤트 하나에 스크립트 목록을 건 선언 블록 원문 조립.
/// 각 원소는 JS 소스, JSON 문자열로 인코딩해서 넣음.
#[allow(clippy::expect_used)]
#[must_use]
pub fn rules_text_with_hooks(event: &str, scripts: &[&str]) -> String {
    let hooks: Vec<String> = scripts
        .iter()
        .map(|script| {
            let script_json = serde_json::to_string(script).expect("script json");
            format!("{{ \"script\": {script_json}, \"timeout_seconds\": 30 }}")
        })
        .collect();
    let block = format!(
        "[{{ \"event\": \"{event}\", \"hooks\": [{}] }}]",
        hooks.join(", ")
    );
    rules_text_with(&block)
}
