//! 승인 규칙 상수. 규칙 파일 이름과 3열 열 이름, 판정 순서를 한곳에 모음.

/// 사용자 설정 폴더의 승인 규칙 파일 이름.
pub const APPROVAL_RULES_FILE_NAME: &str = "approval_rules.jsonc";

/// 규칙 3열의 첫 번째 열 이름. 어떤 동작인지 밝힘.
pub const RULE_ACTION_KEY: &str = "action";

/// 규칙 3열의 두 번째 열 이름. 어디에·무엇을 대상으로 하는지 밝힘.
pub const RULE_RESOURCE_KEY: &str = "resource";

/// 규칙 3열의 세 번째 열 이름. 결과를 밝힘.
pub const RULE_EFFECT_KEY: &str = "effect";

/// 판정 순서. `deny → ask → allow` 순서대로 첫 매칭이 결과를 정함.
pub const RULE_EVALUATION_ORDER: [&str; 3] = ["deny", "ask", "allow"];
