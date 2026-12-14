# 04-2 작업 계획

- 상태: 완료 (T1~T5 독립 리뷰 PASS, 게이트 3종 양쪽 OS 통과, PR #37로 병합 2026-12-13)
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review 11종): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).
- 점검 항목 표 정본 포인터: [plan.md](plan.md) `## 착수 전 점검 항목 표` 절. 이 문서에는 표를 다시 쓰지 않는다.

## 단계

### T1 /compact 2단 압축
- 근거: 상위 기획 반영할 연구 절(2508.21433 가리기 1차·요약 2차, 2610.31710 규칙 추출), 리서치 04-2 질문 1.
- 범위: 도구 출력 잘라내기(모델 호출 없음) → 요약, 보존 목록, 상한·폴백, 원본 보존.
- 금지: 서버 노출(04-3), 상태 라인(04-4).
- 확인: 압축 후에도 현재 지시·미완 작업이 보존됨, 원본이 세션 jsonl에 남아 있음.
- 검증: 게이트 3종(양쪽 OS).
- 산출물: `docs/tasks/04/02-context-memory-index/T1-compact.md` 라운드 보고

### T2 모델 교체 토큰 절약
- 근거: 결정 20(`context_window`), 리서치 04-2 질문 2.
- 범위: 교체 시 임계값 재계산, 더 작은 창이면 미리 압축, 임시 상태 문서, 규칙 추출 보존.
- 금지: 서버 노출, 상태 문서에 파일과 다른 실제 상태 적기.
- 확인: 교체 뒤 새 모델 창 기준으로 압축되고 대화가 이어짐.
- 검증: 게이트 3종(양쪽 OS). 모의 서버로 모델 교체를 확인.
- 산출물: `docs/tasks/04/02-context-memory-index/T2-model-switch.md` 라운드 보고

### T3 메모리 계층
- 근거: 리서치 04-2 질문 3, 1차 조사 질문 5.
- 범위: 색인 매번(유한 상한)·본문 온디맨드, 상시 층 한 줄, 나이 표기·상한.
- 금지: 지시 파일 색인(T4), 규칙 감시(05).
- 확인: 색인은 매번 올라가고 본문은 필요할 때만 읽힘.
- 검증: 게이트 3종(양쪽 OS).
- 산출물: `docs/tasks/04/02-context-memory-index/T3-memory.md` 라운드 보고

### T4 지시 파일 색인·2층 토글
- 근거: 상위 기획 범위 절(3단계 점진 공개, mtime·크기·해시, 2층 토글), 리서치 04-2 질문 4.
- 범위: 스캔 → 색인 → 온디맨드 로드, 요청 경계 mtime+해시 감지, 실패 보존, 압축 직전 재주입, 2층 토글+출처.
- 금지: 슬래시 커맨드 전체(04-4), 규칙 감시(05).
- 확인: 파일 변경이 다음 요청 경계에서 반영됨, 읽기 실패 시 마지막 정상본 보존.
- 검증: 게이트 3종(양쪽 OS).
- 산출물: `docs/tasks/04/02-context-memory-index/T4-index.md` 라운드 보고

### T5 구조 점검 (마지막)
- 범위: 커밋되지 않은 모든 작업 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다.
- 금지: 코드 변경, 커밋, 파일 삭제. 대상 스코어 축소 금지.
- 확인: 표에 대상 파일 전부를 담는다.
- 검증: 주석 전용 경량 게이트 이상, 코드 줄이 바뀌면 게이트 3종.
- 산출물: `docs/tasks/04/02-context-memory-index/T5-structure-check.md`의 구조 점검 표

## 잔여

(착수 후 작성. 04 잔여는 이 절이 정본이고, 05에 넘길 항목은 05 계획 근거 절이 가리킨다.)

- (해소됨 2026-12-14) 아래 T1·T4의 프로덕션 연결 지점은 04-4에서 잇고 닫았다. T2는 `/compact` 연결, T4는 지시 색인 연결과 요청 경계 감지·2층 토글, 압축 입력 1차 가리기는 04-4 `tasks.md` T2·T4 절이 정본이다. 세션 저장(`append_turn`)의 가리기는 여전히 세션 로그 `append_log_line` 경로만 지난다(04-1 결정 그대로).
- T1 압축 연결 지점(리뷰 지적 보정 2026-12-12 기록):
    - `CompactOutcome`·`MessageRecord::replace`·`compact_pipeline`은 지금은 시험에서만 불림. 프로덕션 연결은 04-4 슬래시 커맨드 처리(`/compact` 실행 시 파이프라인 호출 → `MessageRecord::replace`로 전송 맥락 교체)와 04-3 서버 노출(압축 이벤트 알림)에서 잇는다. T1 범위(코어 로직+시험)에서는 호출부를 만들지 않음(미지시 코드 금지).
    - AC 1 "전송 맥락이 `context_window` 이내"는 실제 기본 창(`DEFAULT_CONTEXT_WINDOW` = 65536, 결정 20) 기준 시험(`compact_pipeline.rs`의 `default_context_window_fits_after_stage_one`)으로 확인한다. 인위 창(`BIG_WINDOW`·`TINY_WINDOW`)은 단계 분기 확인용이고, 기본 창 기준이 AC 정본 시험이다.
    - 결정 30 가리기 적용 지점(2026-12-12 T2 리뷰 보정으로 현재 코드에 맞춤): 지금은 `compact_pipeline`이 요약 응답만 `session::redact_text`(어림 가리기 정본)로 가리고 결과에 싣는다. 압축 입력 전체 가리기는 T2에서 되돌렸다(반복 본문 오탐이 창 판정 수치를 흐림). 압축 입력 가리기와 1차 가리기(알고 있는 키 목록, `RecordRedactor` 주입)는 04-3 서버 연동 시 이 지점에 붙인다. 참고: 세션 저장(`session/store.rs`의 `append_turn`)은 지금 가리기를 타지 않는다(세션 로그 `append_log_line`만 `RecordRedactor`를 지난다).
- T4 지시 파일 색인 연결 지점(리뷰 지적 보정 2026-12-12 기록):
    - `agent/instruction_index` 모듈(스캔·색인 조립·감지·보존·본문 로드·재주입 판정·2층 토글)은 지금은 시험에서만 불림. 프로덕션 연결은 04-4 슬래시 커맨드 처리(토글 출력·세션 강제 토글은 `resolve_toggle`을 호출부에서 결정한 뒤 토글 상태 표시에 씀)와 04-3 서버 노출(감지 결과 알림)에서 잇는다. T4 범위(코어 로직+시험)에서는 호출부를 만들지 않음(미지시 코드 금지).
    - 요청 경계 감지 연결: 대화 턴 경계(사용자 입력 수신 지점)에서 `scan_instructions`+`detect_changes`를 부르고 바뀐 파일만 재읽는 흐름은 04-4 대화 루프 연동 시 붙인다. 지시 주입 지점은 상위 기획 범위 절("지시 파일 색인 관리")이 정한 자리(요청 앞 고정)를 따른다.
    - 압축 직전 재주입 연결: `needs_reinjection` 판정은 `compact_pipeline` 호출 전에 평가하고, 지시 텍스트 재주입은 결정 71(지시 파일·스킬 본문은 요약 대상에서 빼고 압축 후 재주입)의 재주입 지점에 붙인다. 그 지점은 T1 잔여 절의 `/compact` 파이프라인 호출부(04-4)와 같은 자리다.
- T5 구조 점검 잔여(2026-12-12 기록):
    - 표 정본: `docs/tasks/04/02-context-memory-index/T5-structure-check.md` "구조 점검 표" 절(파일마다 한 줄). 위반 항목·대상 파일·세부 식별자는 그 표가 정본이고 이 절은 처치만 적는다.
    - (1) `crates/snap-core/src/consts/model_switch.rs` — 상수 0개 빈 자리 파일. `consts/mod.rs`의 `pub mod model_switch;` 선언은 살아 있지만 안의 상수가 0개고 상수를 쓰는 코드도 없다. 문구는 `locale/ko|en/model_switch.rs`가, 창 판정 값은 결정 20 기본 상수가 맡는다. **처리 완료(2026-12-12 사용자 허락)**: 파일을 휴지통(`.local/trash/04-2-T5-fix-4/`)으로 옮기고 `consts/mod.rs`의 선언을 함께 제거했다.
    - (2) `crates/snap-core/tests/agent/memory/index_load.rs` — 서로 다른 요구 3종이 몰린 시험 파일(PROJECT_RULES "서로 다른 요구가 몰린 시험 파일" 위반). 대상 시험 7종과 요구 구분은 위 표 행이 정본이다. **처리 완료(2026-12-12 사용자 허락)**: 경로 고정 2종은 `paths.rs`, 색인 로드+상한 3종은 `index_load.rs`, 본문 온디맨드 2종은 `body_load.rs`로 나눴다. 시험 이름·개수는 그대로다.

## 테스트 계획

가짜 승인자와 모의 서버를 주입하고 네트워크 없이 확인한다.
- 시험 파일은 변경 이유 기준으로 나눈다.

## DoD

- 상위 기획 AC 1~10 중 04-2 범위(AC 3·4·5·9)를 충족한다.
- 게이트 3종 통과, Windows 로컬·WSL Ubuntu 게이트 3종을 같은 커밋에서 한 번씩 검증한다.
- `docs/reviews/04/`에 리뷰 PASS 기록이 있다.
- 구조 점검 표 산출물이 있고 위반 잔여를 이 절에 남겼다.
- 문서 연쇄 반영 목록 완료.