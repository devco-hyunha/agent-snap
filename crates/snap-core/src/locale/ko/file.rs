//! 파일 도구 문구. 읽기·쓰기·편집이 모델에 넘기는 사람 문구만 둠.

/// 빈 파일 읽기 안내.
pub const FILE_EMPTY: &str = "파일이 비어 있습니다";

/// 기본 읽기 상한 초과 거부. 구간 읽기·검색 안내.
pub const FILE_READ_OVER_LIMIT: &str =
    "파일이 읽기 상한을 넘습니다. offset·limit으로 구간을 읽거나 grep으로 검색하세요";

/// 이미지 파일 용량 상한(5MiB) 초과 안내.
pub const FILE_IMAGE_OVER_LIMIT: &str = "이미지 파일이 5MiB 상한을 넘어 첨부하지 않았습니다";

/// 파일 삭제 성공 접두 문구.
pub const FILE_DELETE_DONE: &str = "삭제 완료";

/// 파일 이동 성공 접두 문구.
pub const FILE_MOVE_DONE: &str = "이동 완료";

/// 마지막 읽기 이후 외부 변경으로 편집 거부 안내.
pub const FILE_EXTERNALLY_MODIFIED: &str =
    "파일이 마지막 읽기 이후 외부에서 변경되었습니다. 다시 읽고 편집하세요";

/// 마지막 줄 이후 구간 시작 안내. 파일 전체 줄 수를 뒤에 붙임.
pub const FILE_RANGE_PAST_END: &str = "구간 시작 줄이 파일 마지막 줄보다 뒤입니다";

/// 인자 형식 오류 안내. 인자 이름을 뒤에 붙임.
pub const FILE_INVALID_NUMBER: &str = "인자 값이 1 이상 정수가 아닙니다";

/// 인자 결손 안내. 인자 이름을 뒤에 붙임.
pub const FILE_MISSING_ARGUMENT: &str = "인자가 없습니다";

/// 인자 빈 값 안내. 인자 이름을 뒤에 붙임.
pub const FILE_EMPTY_ARGUMENT: &str = "인자 값이 비어 있습니다";

/// 파일 읽기 실패. 경로만 밝힘.
pub const FILE_READ_FAILED: &str = "파일을 읽을 수 없습니다";

/// 파일 쓰기 실패. 경로만 밝힘.
pub const FILE_WRITE_FAILED: &str = "파일에 쓸 수 없습니다";

/// 쓰기 성공 문구. 새 파일을 만들었음을 밝힘.
pub const FILE_WRITE_CREATED: &str = "새 파일을 만들었습니다";

/// 쓰기 성공 문구. 기존 파일을 통째로 바꿨음을 밝힘.
pub const FILE_WRITE_REPLACED: &str = "기존 파일을 통째로 바꿨습니다";

/// 쓰기 성공 안내에 붙이는 문구. 부분 변경은 편집 도구를 쓰라는 안내.
pub const FILE_WRITE_PARTIAL_HINT: &str = "부분 변경은 edit_file을 사용하세요";

/// 편집 성공 문구. 파일 표시 뒤에 붙임.
pub const FILE_EDIT_DONE: &str = "한 곳을 바꿨습니다";

/// 편집 실패 안내. 파일에서 한 번도 일치하지 않았음을 밝힘.
pub const FILE_EDIT_NOT_FOUND: &str = "old_string이 파일에서 한 번도 발견되지 않았습니다";

/// 편집 실패 안내. 여러 곳에서 일치해 위치를 못 잡았음을 밝힘.
pub const FILE_EDIT_MULTIPLE: &str =
    "old_string이 여러 곳에서 일치합니다. 한 번만 일치하도록 더 긴 문자열로 보내세요";

/// 읽기 스키마의 `path` 설명.
pub const FILE_SCHEMA_PATH: &str = "작업 폴더 안 파일 경로";

/// 읽기 스키마의 `offset` 설명.
pub const FILE_SCHEMA_OFFSET: &str = "읽기 시작 줄 번호(1부터 시작, 기본 1)";

/// 읽기 스키마의 `limit` 설명.
pub const FILE_SCHEMA_LIMIT: &str = "읽을 줄 수";

/// 쓰기 스키마의 `content` 설명.
pub const FILE_SCHEMA_CONTENT: &str = "파일 본문에 쓸 문자열";

/// 편집 스키마의 `old_string` 설명.
pub const FILE_SCHEMA_OLD: &str = "찾아 바꿀 문자열. 파일에서 한 번만 일치해야 함";

/// 편집 스키마의 `new_string` 설명.
pub const FILE_SCHEMA_NEW: &str = "바꿀 문자열";
