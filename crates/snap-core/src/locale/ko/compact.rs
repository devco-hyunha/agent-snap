//! 한국어 압축 문구. 2단 압축 알림·거부·폴백 문구를 한곳에 모음.

/// 1단 압축(도구 출력 잘라내기) 성공 알림. 잘린 도구 결과 수를 뒤에 붙임.
pub const COMPACT_PRUNED: &str = "오래된 도구 출력을 잘라냈습니다";

/// 2단 압축(요약) 성공 알림. 요약에 남은 지시·제약 수를 뒤에 붙임.
pub const COMPACT_SUMMARIZED: &str =
    "이전 대화를 요약으로 줄였습니다. 현재 지시·승인·제약·미완 작업은 보존했습니다";

/// 압축 후 지시 파일 재주입 알림.
pub const COMPACT_RULES_REINJECTED: &str = "지시 파일을 다시 실었습니다";

/// 요약 후에도 창 한도를 넘지 않아 압축을 거부할 때 문구. 1단 폴백 결과를 뒤에 붙임.
pub const COMPACT_REFUSED: &str = "압축 후에도 한도를 넘습니다. 도구 출력 잘라내기만 시도했습니다";

/// 요약 반복 상한 초과로 백오프할 때 문구. 대기 조건을 뒤에 붙임.
pub const COMPACT_BACKOFF: &str =
    "요약 압축을 상한만큼 시도했습니다. 대화가 더 자란 뒤 다시 시도합니다";

/// 요약 응답이 구조화 템플릿에 맞지 않을 때 문구.
pub const COMPACT_TEMPLATE_MISSING: &str = "요약 응답이 구조화 템플릿에 맞지 않습니다";

/// 요약 응답이 비어 있을 때 문구.
pub const COMPACT_SUMMARY_EMPTY: &str = "요약 응답이 비어 있습니다";

/// 압축 대상이 없어 건너뛸 때 문구.
pub const COMPACT_NOTHING_TO_DO: &str = "줄일 대화가 없습니다";

/// 제약 후보 마커 목록. 사용자 행에 이 표현이 있으면 지시·승인·금지 후보로 봄.
/// 언어별로 다른 문구를 두고, 로직은 행에 이 목록이 들어 있는지만 본다(문구는 로케일이 정본).
pub const COMPACT_CONSTRAINT_MARKERS: [&str; 9] = [
    "지 마",
    "지 말",
    "금지",
    "빼고",
    "제외",
    "허락",
    "승인",
    "반드시",
    "오직",
];
