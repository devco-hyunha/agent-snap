//! 파일 도구 차단 상수. 파일 도구에서 다루지 않는 파일 이름 규칙만 둠.

use crate::consts::defaults::CREDENTIALS_FILE_NAME;
use crate::consts::defaults::SNAP_FILE_NAME;
use crate::consts::rules::APPROVAL_PATTERNS_FILE_NAME;
use crate::consts::rules::APPROVAL_RULES_FILE_NAME;

/// 파일 도구가 읽기·쓰기·목록·검색에서 다루지 않는 파일 이름.
///
/// 사용자 설정 폴더와 작업 폴더(하위 포함) 둘 다에서 같은 이름 규칙으로 막음(승인 규칙·패턴 파일 포함).
pub const BLOCKED_FILE_NAMES: [&str; 4] = [
    SNAP_FILE_NAME,
    CREDENTIALS_FILE_NAME,
    APPROVAL_RULES_FILE_NAME,
    APPROVAL_PATTERNS_FILE_NAME,
];

/// 파일 도구가 다루지 않는 파일 이름 접두어. `.env`로 시작하는 이름은 모두 막음.
pub const BLOCKED_NAME_PREFIX: &str = ".env";
