//! 규칙 저장. 패턴 단위 행만 받고, 비밀 검사 후 사용자 설정 폴더 파일에 씀.
//! 결정 30: 명령 문자열 통째가 아니라 패턴 단위(명령 접두·도구 이름)만 저장.
//! `config_dir`는 이미 만들어진 사용자 설정 폴더 경로(`snap_file_in`과 같은 관례).

use std::path::Path;

use crate::consts::rules::APPROVAL_RULES_FILE_NAME;
use crate::tools::approval::rule_type::RuleRow;
use crate::tools::approval::secret_check::has_secret_fragment;
use crate::tools::approval::store::error::RuleStoreError;
use crate::tools::approval::store::serialize::rules_to_text;

/// 규칙 행들을 규칙 파일에 저장. 비밀 조각이 하나라도 있으면 거부하고 아무것도 쓰지 않음.
pub fn save_rules(config_dir: &Path, rules: &[RuleRow]) -> Result<(), RuleStoreError> {
    if rules.iter().any(|rule| has_secret_fragment(&rule.resource)) {
        return Err(RuleStoreError::SecretRejected);
    }
    let text = rules_to_text(rules);
    std::fs::write(rules_path(config_dir), text).map_err(|_| RuleStoreError::SaveFailed)
}

/// 사용자 설정 폴더 안 규칙 파일 경로.
pub fn rules_path(config_dir: &Path) -> std::path::PathBuf {
    config_dir.join(APPROVAL_RULES_FILE_NAME)
}
