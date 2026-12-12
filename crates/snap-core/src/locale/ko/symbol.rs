//! 한국어 심볼 도구 문구. 심볼 탐색·교체·진단이 모델에 넘기는 사람 문구만 둠.

/// `find_symbol` 설명. 안전 순서 권고를 포함.
pub const SYMBOL_DESCRIPTION_FIND: &str =
    "이름으로 심볼 위치를 찾음. 교체 전에는 find_refs로 참조 목록을 먼저 확인함";

/// `file_symbols` 설명.
pub const SYMBOL_DESCRIPTION_OVERVIEW: &str = "파일 안 심볼 개요 목록. 이름·종류·줄 위치를 표시";

/// `find_refs` 설명. 폴백 표시 규칙을 밝힘.
pub const SYMBOL_DESCRIPTION_REFS: &str =
    "심볼 참조 지점 목록. 트리로 못 찾으면 텍스트 검색으로 폴백하고 그 사실을 표시";

/// `find_declaration` 설명.
pub const SYMBOL_DESCRIPTION_DECLARATION: &str =
    "심볼 선언 위치. 파싱 실패 시 텍스트 검색으로 폴백";

/// `replace_symbol` 설명. 안전 순서 권고를 포함.
pub const SYMBOL_DESCRIPTION_REPLACE: &str =
    "심볼 단위 코드 교체. 참조 목록(find_refs)을 먼저 확인한 뒤 교체함";

/// `rename_symbol` 설명. 안전 순서 권고를 포함.
pub const SYMBOL_DESCRIPTION_RENAME: &str =
    "심볼 이름 바꾸기. 참조 목록(find_refs)을 먼저 확인한 뒤 바꿈";

/// `file_diagnostics` 설명.
pub const SYMBOL_DESCRIPTION_DIAGNOSTICS: &str =
    "파일 진단 목록. 필요한 언어 서버만 띄워 진단을 심볼 단위로 묶음";

/// 심볼 이름 인자 설명.
pub const SYMBOL_SCHEMA_SYMBOL: &str = "찾을 심볼 이름";

/// 파일 경로 인자 설명.
pub const SYMBOL_SCHEMA_PATH: &str = "작업 폴더 안 파일 경로";

/// 새 이름 인자 설명.
pub const SYMBOL_SCHEMA_NEW_NAME: &str = "바꿀 심볼 이름";

/// 새 코드 본문 인자 설명.
pub const SYMBOL_SCHEMA_REPLACEMENT: &str = "교체할 새 코드 본문";

/// 최소 심각도 인자 설명.
pub const SYMBOL_SCHEMA_MIN_SEVERITY: &str = "표시할 최소 심각도. 1=오류, 2=경고, 3=정보, 4=힌트이고 1에 가까울수록 강함. 기본값 1은 전부 표시하고, 이 값을 올리면 숫자가 큰 약한 신호부터 잘림";

/// 표시 항목 수 상한 인자 설명.
pub const SYMBOL_SCHEMA_MAX_ITEMS: &str = "표시할 항목 수 상한";

/// 심볼 종류 인자 설명.
pub const SYMBOL_SCHEMA_KIND: &str = "심볼 종류 이름(예: function, class). 비우면 전부";

/// 심볼 종류 없이 이름만 맞는 심볼을 찾지 못한 안내.
pub const SYMBOL_NOT_FOUND: &str = "이름과 일치하는 심볼이 없습니다";

/// 해당 언어 파서가 없어 텍스트 검색으로 폴백한 안내.
pub const SYMBOL_FALLBACK_TEXT: &str = "텍스트 검색 기반";

/// 파싱 실패로 텍스트 검색으로 폴백한 안내.
pub const SYMBOL_FALLBACK_PARSE: &str = "트리 파싱에 실패해 텍스트 검색으로 대체했습니다";

/// 결과에 붙이는 심볼 수 안내. 수를 뒤에 붙임.
pub const SYMBOL_COUNT: &str = "심볼 수";

/// 결과에 붙이는 잘린 항목 수 안내. 수를 뒤에 붙임.
pub const SYMBOL_OMITTED: &str = "상한을 넘어 표시하지 않은 항목 수";

/// 결과에 붙이는 진단 수 안내. 수를 뒤에 붙임.
pub const SYMBOL_DIAGNOSTICS_COUNT: &str = "진단 수";

/// 결과에 붙이는 심각도 필터 안내.
pub const SYMBOL_DIAGNOSTICS_FILTER: &str = "심각도 필터 이상만 표시";

/// 진단 대기가 시간 상한을 넘은 거부 안내.
pub const SYMBOL_DIAGNOSTICS_TIMEOUT: &str = "진단 대기가 시간 상한을 넘었습니다";

/// 언어 서버가 없어 진단할 수 없다는 거부 안내.
pub const SYMBOL_DIAGNOSTICS_NO_SERVER: &str = "이 언어의 진단 서버를 찾을 수 없습니다";

/// 진단 서버 실행 실패 거부 안내.
pub const SYMBOL_DIAGNOSTICS_START_FAILED: &str = "진단 서버를 시작할 수 없습니다";

/// 심볼 이름에 텍스트 검색이 못 쓰는 문자가 있어 폴백을 못 한 안내.
pub const SYMBOL_FALLBACK_PATTERN_FAILED: &str =
    "이름에 텍스트 검색 정규식 예약 문자가 있어 텍스트 검색 폴백을 할 수 없습니다";

/// 교체·이름 바꾸기 성공 문구. 파일 표시 뒤에 붙임.
pub const SYMBOL_EDIT_DONE: &str = "심볼 단위로 바꿨습니다";

/// 교체 실패 안내. 심볼 위치를 못 잡았음을 밝힘.
pub const SYMBOL_REPLACE_NOT_FOUND: &str =
    "교체할 심볼 위치를 찾지 못했습니다. find_refs로 참조를 먼저 확인하세요";

/// 이름 바꾸기 실패 안내. 새 이름이 기존 이름과 같음을 밝힘.
pub const SYMBOL_RENAME_SAME: &str = "새 이름이 기존 이름과 같습니다";
