//! 세션 저장 상수. 저장 위치·파일 형식만 둠.

/// 세션 저장 폴더 이름. 작업 폴더 아래에 씀.
pub const SESSION_DIR_NAME: &str = ".snap/sessions";

/// 세션 파일 형식. 한 턴마다 한 줄(jsonl).
pub const SESSION_FILE_EXT: &str = "jsonl";

/// 세션 메타데이터 파일 접미사. 이름 한 칸만 담는 json.
pub const SESSION_META_SUFFIX: &str = "meta.json";

/// 사이드 채팅 별도 스레드 파일 접미사. 세션 ID 뒤에 붙여 `<세션 ID>-side.jsonl`로 씀.
pub const SIDE_THREAD_SUFFIX: &str = "-side";

/// 아카이브 폴더 이름. 세션 파일을 여기서 보존하고 목록에서 뺌.
pub const SESSION_ARCHIVE_DIR_NAME: &str = ".snap/sessions-archive";

/// 입력 토큰 어림 나누기 값. 글자 수를 이 값으로 나눠 토큰 수로 어림.
pub const CHARS_PER_TOKEN_DIVISOR: usize = 4;

/// 임시 상태 문서 저장 폴더 이름. 작업 폴더 아래에 씀.
pub const SNAP_DIR_NAME: &str = ".snap";

/// 임시 상태 문서 파일 이름. 프로젝트별 단일 파일.
pub const STATE_FILE_NAME: &str = "state.md";

/// interrupt로 멈춘 지점 표시 파일 확장자. 세션 ID 뒤에 붙여 씀.
pub const INTERRUPT_MARK_FILE_EXT: &str = "interrupted.json";

/// 첫 턴 입력에서 자동 추출할 세션 제목 최대 글자 수.
pub const SESSION_AUTO_TITLE_MAX_CHARS: usize = 40;
