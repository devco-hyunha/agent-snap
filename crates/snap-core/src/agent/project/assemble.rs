//! 계층 조립. 쌓인 층을 순서대로 붙이고 중복 지시를 한 곳만 싣고 상한을 넘기면 표시.
//! 순서 규칙: 구체적일수록 우선(작업 폴더 앞), 조상 방향은 뒤에 누적.
//! 사용자 지시 최상위 규칙은 대화 경로(04 배치)가 맡고, 이 파일은 파일 계층만 다룸.

use crate::agent::project::hierarchy::LayerRead;
use crate::agent::project::hierarchy::LayeredRules;
use crate::consts::agent::PROJECT_RULES_MAX_BYTES;
use crate::locale::agent::PROJECT_RULES_OVER_LIMIT;

/// 계층 합본을 루프가 보내는 원문 한 덩어리로 조립. 원문 없음·빈 원문에는 없음.
#[must_use]
pub fn assemble_rules(layers: &LayeredRules) -> Option<String> {
    let mut blocks = Vec::new();
    let mut seen = Vec::new();
    for layer in layers.layers() {
        let LayerRead::Present { text } = layer else {
            continue;
        };
        let trimmed = text.trim();
        if trimmed.is_empty() || seen.contains(&trimmed) {
            continue;
        }
        seen.push(trimmed);
        blocks.push(trimmed.to_owned());
    }
    (!blocks.is_empty()).then(|| blocks.join("\n\n"))
}

/// 계층 전체 합본이 상한을 넘기면 길이 표시. 넘기지 않았거나 원문 없으면 없음.
#[must_use]
pub fn over_limit_notice(layers: &LayeredRules) -> Option<String> {
    let assembled = assemble_rules(layers)?;
    let bytes = assembled.len();
    let is_over = bytes > PROJECT_RULES_MAX_BYTES;
    is_over.then(|| format!("{PROJECT_RULES_OVER_LIMIT}: {bytes}"))
}
