//! 컨텍스트 저널·상태 블록·원문 회수 상수 정본.

/// 세션 저널 파일 확장자.
pub const JOURNAL_FILE_EXT: &str = "journal.jsonl";

/// 도구 오류 저널 기본 가중치.
pub const WEIGHT_TOOL_ERROR: f64 = 900.0;

/// 결정 저널 기본 가중치.
pub const WEIGHT_DECISION: f64 = 700.0;

/// 사용자 요청 저널 기본 가중치.
pub const WEIGHT_PROMPT: f64 = 500.0;

/// 파일 편집 저널 기본 가중치.
pub const WEIGHT_EDIT: f64 = 400.0;

/// 색인 출처 저널 기본 가중치.
pub const WEIGHT_INDEX: f64 = 200.0;

/// 점수 감쇠 반감기(턴 단위).
pub const DECAY_HALF_LIFE_TURNS: f64 = 4.0;

/// 점수 감쇠 하한 계수.
pub const DECAY_FLOOR: f64 = 0.25;

/// 점수 감쇠 가변 폭 계수.
pub const DECAY_SPAN: f64 = 0.75;

/// 가중치 정규화 제수.
pub const SCORE_DIVISOR: f64 = 1000.0;

/// 섹션당 후보 상한.
pub const SECTION_CANDIDATE_CAP: usize = 85;

/// 전체 후보 상한.
pub const TOTAL_CANDIDATE_CAP: usize = 340;

/// `<snap_state>` 전체 바이트 예산.
pub const STATE_BLOCK_BUDGET_BYTES: usize = 2048;

/// 본문 포인터 치환 임계 바이트.
pub const STATE_POINTER_THRESHOLD_BYTES: usize = 640;

/// 동일 섹션 연속 선택 감쇠 비율.
pub const STATE_SECTION_DIMINISH: f64 = 0.7;

/// BM25 용어 빈도 포화 계수 `k1`.
pub const BM25_K1: f64 = 1.2;

/// BM25 문서 길이 보정 계수 `b`.
pub const BM25_B: f64 = 0.75;

/// 원문 회수 최소 BM25 점수 컷오프.
pub const RECALL_MIN_SCORE: f64 = 5.0;

/// MMR 관련도 가중치.
pub const MMR_RELEVANCE_WEIGHT: f64 = 0.7;

/// MMR 중복 억제 가중치.
pub const MMR_REDUNDANCY_WEIGHT: f64 = 0.3;

/// `ctx_search` 출력 바이트 예산.
pub const RECALL_BUDGET_BYTES: usize = 2048;

/// `ctx_resume` 단건 복원 창 바이트 상한.
pub const RESUME_CAP_BYTES: usize = 2048;
