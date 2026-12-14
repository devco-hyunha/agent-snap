//! 한국어 세션 문구. 저장·이어 가기·가리기 실패 문구를 한곳에 모음.

/// 세션 파일을 읽거나 쓰지 못했을 때 문구.
pub const IO_FAILED: &str = "세션 파일을 저장하거나 읽을 수 없습니다";

/// 턴 기록을 json로 바꾸지 못했을 때 문구.
pub const JSON_FAILED: &str = "세션 기록을 정리할 수 없습니다";

/// 세션 파일을 읽지 못했을 때 문구.
pub const READ_FAILED: &str = "세션 파일을 읽을 수 없습니다";

/// 잘린 줄을 건너뛸 때 이유 문구.
pub const LINE_SKIPPED_REASONS: &str = "형식이 맞지 않는 줄은 건너뛰었습니다";

/// 세션 폴더 밖 세션 파일 접근을 거부할 때 문구. 경로는 붙이지 않음.
pub const SESSION_OUT_OF_SCOPE: &str = "지정한 프로젝트 폴더 아래 세션만 읽을 수 있습니다";

/// 지정한 세션 ID가 없을 때 문구. 후보 목록을 보여 준 뒤 고르게 함.
pub const SESSION_ID_NOT_FOUND: &str = "지정한 세션 ID를 찾을 수 없습니다. 목록에서 고르세요";

/// 세션 전환 성공 표시 문구. 세션 ID를 뒤에 붙임.
pub const SESSION_SWITCHED: &str = "세션을 전환했습니다";
