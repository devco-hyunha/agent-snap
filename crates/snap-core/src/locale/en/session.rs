//! 영어 세션 문구. 저장·이어 가기·가리기 실패 문구를 한곳에 모음.

/// 세션 파일을 읽거나 쓰지 못했을 때 문구.
pub const IO_FAILED: &str = "The session file could not be read or written";

/// 턴 기록을 json로 바꾸지 못했을 때 문구.
pub const JSON_FAILED: &str = "The session record could not be serialized";

/// 세션 파일을 읽지 못했을 때 문구.
pub const READ_FAILED: &str = "The session file could not be read";

/// 잘린 줄을 건너뛸 때 이유 문구.
pub const LINE_SKIPPED_REASONS: &str = "Lines with an invalid format were skipped";

/// 세션 폴더 밖 세션 파일 접근을 거부할 때 문구. 경로는 붙이지 않음.
pub const SESSION_OUT_OF_SCOPE: &str =
    "Only sessions under the specified project folder can be read";

/// 지정한 세션 ID가 없을 때 문구. 후보 목록을 보여 준 뒤 고르게 함.
pub const SESSION_ID_NOT_FOUND: &str = "The session id was not found. Pick one from the list";

/// 세션 전환 성공 표시 문구. 세션 ID를 뒤에 붙임.
pub const SESSION_SWITCHED: &str = "Session switched";
