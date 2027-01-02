//! 영어 파일 도구 문구. 읽기·쓰기·편집이 모델에 넘기는 사람 문구만 둠.

/// 빈 파일 읽기 안내.
pub const FILE_EMPTY: &str = "File is empty";

/// 기본 읽기 상한 초과 거부. 구간 읽기·검색 안내.
pub const FILE_READ_OVER_LIMIT: &str =
    "File exceeds the read limit. Use offset and limit for a range, or grep to search";

/// 이미지 파일 용량 상한(5MiB) 초과 안내.
pub const FILE_IMAGE_OVER_LIMIT: &str = "Image file exceeds the 5MiB limit and was not attached";

/// 파일 삭제 성공 접두 문구.
pub const FILE_DELETE_DONE: &str = "Deleted";

/// 파일 이동 성공 접두 문구.
pub const FILE_MOVE_DONE: &str = "Moved";

/// 마지막 읽기 이후 외부 변경으로 편집 거부 안내.
pub const FILE_EXTERNALLY_MODIFIED: &str =
    "File was modified externally after last read. Read it again before editing";

/// 마지막 줄 이후 구간 시작 안내. 파일 전체 줄 수를 뒤에 붙임.
pub const FILE_RANGE_PAST_END: &str = "Range start line is past the last line of the file";

/// 인자 형식 오류 안내. 인자 이름을 뒤에 붙임.
pub const FILE_INVALID_NUMBER: &str = "Argument value is not a positive integer";

/// 인자 결손 안내. 인자 이름을 뒤에 붙임.
pub const FILE_MISSING_ARGUMENT: &str = "Missing argument";

/// 인자 빈 값 안내. 인자 이름을 뒤에 붙임.
pub const FILE_EMPTY_ARGUMENT: &str = "Argument value is empty";

/// 파일 읽기 실패. 경로만 밝힘.
pub const FILE_READ_FAILED: &str = "Failed to read the file";

/// 파일 쓰기 실패. 경로만 밝힘.
pub const FILE_WRITE_FAILED: &str = "Failed to write the file";

/// 쓰기 성공 문구. 새 파일을 만들었음을 밝힘.
pub const FILE_WRITE_CREATED: &str = "Created a new file";

/// 쓰기 성공 문구. 기존 파일을 통째로 바꿨음을 밝힘.
pub const FILE_WRITE_REPLACED: &str = "Replaced the existing file";

/// 쓰기 성공 안내에 붙이는 문구. 부분 변경은 편집 도구를 쓰라는 안내.
pub const FILE_WRITE_PARTIAL_HINT: &str = "Use edit_file for partial changes";

/// 편집 성공 문구. 파일 표시 뒤에 붙임.
pub const FILE_EDIT_DONE: &str = "Replaced one place";

/// 편집 실패 안내. 파일에서 한 번도 일치하지 않았음을 밝힘.
pub const FILE_EDIT_NOT_FOUND: &str = "old_string was not found in the file";

/// 편집 실패 안내. 여러 곳에서 일치해 위치를 못 잡았음을 밝힘.
pub const FILE_EDIT_MULTIPLE: &str =
    "old_string matches multiple places. Send a longer string that matches once";

/// 읽기 스키마의 `path` 설명.
pub const FILE_SCHEMA_PATH: &str = "File path inside the working folder";

/// 읽기 스키마의 `offset` 설명.
pub const FILE_SCHEMA_OFFSET: &str = "First line to read (1-based, defaults to 1)";

/// 읽기 스키마의 `limit` 설명.
pub const FILE_SCHEMA_LIMIT: &str = "Number of lines to read";

/// 쓰기 스키마의 `content` 설명.
pub const FILE_SCHEMA_CONTENT: &str = "String to write into the file";

/// 편집 스키마의 `old_string` 설명.
pub const FILE_SCHEMA_OLD: &str = "String to find and replace. Must match the file exactly once";

/// 편집 스키마의 `new_string` 설명.
pub const FILE_SCHEMA_NEW: &str = "Replacement string";
