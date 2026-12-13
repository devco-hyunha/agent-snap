//! 메모리 계층 상수. 저장 폴더·파일 이름·색인 상한만 둠(문구는 `locale/`이 정본).

/// 메모리 저장 폴더 이름. 프로젝트 설정 폴더 아래에 씀(결정 73).
pub const MEMORY_DIR_NAME: &str = "memory";

/// 메모리 색인 파일 이름. 매번 로드되는 한 파일(결정 73).
pub const MEMORY_INDEX_FILE_NAME: &str = "MEMORY.md";

/// 메모리 색인 상한 바이트. 넘으면 초과분을 싣지 않고 표시(문구는 locale 정본).
pub const MEMORY_INDEX_MAX_BYTES: usize = 25 * 1024;
