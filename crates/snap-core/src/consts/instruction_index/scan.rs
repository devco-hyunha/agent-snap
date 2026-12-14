//! 스캔 상수. 색인 대상 확장자와 색인 행 상한만 둠.

/// 색인 대상 지시 파일 확장자. 스캔이 이 확장자만 색인으로 모음.
pub const SCAN_EXTENSIONS: [&str; 3] = ["md", "mdc", "txt"];

/// 색인 대상 파일 이름. 확장자 없이 이 이름이면 지시 파일로 봄.
pub const SCAN_FILE_NAMES: [&str; 3] = ["AGENTS", "CLAUDE", "GEMINI"];

/// 색인 상한 행 수. 넘으면 초과분을 싣지 않고 표시(버림 규칙은 메모리 색인과 같은 관행).
pub const SCAN_MAX_ENTRIES: usize = 200;
