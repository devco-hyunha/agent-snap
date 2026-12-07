//! 규칙 파일 읽기. 사용자 설정 폴더의 규칙 파일을 행 목록으로 옮김.
//! 파일 없음은 빈 목록(규칙 없음 = 전부 확인), 그 밖의 읽기 실패는 에러로 드러냄.

use std::io::ErrorKind;
use std::path::Path;

use crate::tools::approval::rule_type::RuleRow;
use crate::tools::approval::store::error::RuleStoreError;
use crate::tools::approval::store::save::rules_path;
use crate::tools::approval::store::serialize::rules_from_text;

/// 규칙 파일을 읽어 행 목록으로 만듦. 파일이 없으면 빈 목록, 다른 실패는 `ReadFailed`.
pub fn load_rules(config_dir: &Path) -> Result<Vec<RuleRow>, RuleStoreError> {
    let path = rules_path(config_dir);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(_) => return Err(RuleStoreError::ReadFailed),
    };
    rules_from_text(&text)
}
