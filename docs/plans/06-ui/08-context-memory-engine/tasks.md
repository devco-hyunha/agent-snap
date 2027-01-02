# 08-context-memory-engine: 컨텍스트 압축 엔진 · 다종 `@` 주입 · 메모리 계층 — 작업 목록

- 상태: 완료 (2027-01-02 T1~T7·T-FIN 독립 리뷰 r2 PASS)
- 상위: [plan.md](plan.md) · 명세: [spec.md](spec.md)

## T1: 결정론적 세션 저널 및 `<snap_state>` 상태 블록 렌더러
- 단계: `JournalStore` 트레이트·`JsonlJournalStore`(단조 `seq`·크래시 마지막 줄 복구) 구현, 5종 가중치·반감기 4턴 감쇠·반복 보너스 점수 모델, 6섹션 2048B 렌더러 및 640B 초과 포인터 치환(중간 절단 금지).
- 테스트: 결정론(동일 입력=동일 바이트)·크래시 복구·점수/감쇠·640B 포인터·2048B 상한 단위 시험.
- DoD: AC 1 충족, Rust 게이트 3종 통과, 100줄 규칙 준수.
- 확인: `docs/tasks/06/08-context-memory-engine/T1-journal-state-block.md`

## T2: 원문 회수 도구 `ctx_search` / `ctx_resume` 등록
- 단계: 코드 식별자(`camelCase`/`snake_case`/경로)·한국어 2-gram 토크나이저, 순수 Rust BM25 + MMR(`0.7/0.3`, 최소 점수 5, 예산 2048B), `ctx_search`·`ctx_resume` 도구 구현 및 기본 레지스트리 등록.
- 테스트: 한국어/코드 식별자 회수·MMR 다양성·최소 점수 5 컷오프·2048B 예산·`seq` 복원 단위 시험.
- DoD: AC 2 충족, Rust 게이트 3종 통과.
- 확인: `docs/tasks/06/08-context-memory-engine/T2-ctx-recall-tools.md`

## T3: 실제 LLM 핸드오프 요약 · SJC · 제약/백오프 영속 · 압축 SSE 알림 (D71)
- 단계: `compact/pipeline.rs` 100줄 책임 분리, `compact_session_turns`·`POST /sessions/{id}/compact` 실제 LLM 요약 호출 + 경량 SJC(실패 시 폴백), `AttemptState`/`ConstraintRegistry` 세션 영속, `LiveEvent::CompactNotice` SSE 발행 및 알림 `_` 폐기 제거.
- 테스트: 모의 서버 LLM 요약 성공/SJC 실패 폴백·영속 재로드·SSE 이벤트 발행 통합 시험.
- DoD: AC 3 충족, Rust 게이트 3종 통과.
- 확인: `docs/tasks/06/08-context-memory-engine/T3-llm-compact-sjc-sse.md`

## T4: 임시 상태 문서(D72) · 지시 파일 색인 2층 토글/감지/재주입(04-2)
- 단계: `.snap/state.md` 경계 시점(압축 직전·단계 완료·모델 교체) 자동 갱신·세션 재개 로드, `instruction_index/{toggle,detect,reinject,preserve}` 서버 요청 경계 배선.
- 테스트: 경계 갱신·재개 로드·mtime/해시 감지·압축 후 재주입 단위/통합 시험.
- DoD: AC 4 충족, Rust 게이트 3종 통과.
- 확인: `docs/tasks/06/08-context-memory-engine/T4-state-doc-index-wiring.md`

## T5: 메모리 계층 정합화(D73·D120) · 사용자 지시 최상위 배치(D74) · 세션 지목 호출(D69)
- 단계: 설정 홈 프로젝트별 해시 메모리 경로 통일, 승인 게이트 경유 `memory_write`/`memory_delete`(비밀 조각 차단·`AGENTS.md` 중복 경고), `assemble_top_first` 배선, 같은/다른 프로젝트 세션 지목 호출 서버 API 추가.
- 테스트: 프로젝트별 경로 격리·승인/비밀 차단/중복 경고·최상위 배치·타 프로젝트 범위 외 경로 거부 시험.
- DoD: AC 5 충족, Rust 게이트 3종 통과.
- 확인: `docs/tasks/06/08-context-memory-engine/T5-memory-top-session-address.md`

## T6: 다종 `@` 컨텍스트 서버 주입 API (`P-CORE-11`, D119)
- 단계: `TurnRequestBody.context_items` 추가, `@folder`·`@diff`·`@symbol`·`@terminal`·`@url`(1회 허용+SSRF 차단)·`@rules`·`@session` 주입기 구현 및 항목별/총 바이트 예산 상한 적용.
- 테스트: 7종 주입 동작·비밀 파일/경로 탈출 차단·`@url` 사설/루프백 IP SSRF 차단·예산 상한 시험.
- DoD: AC 6 충족, Rust 게이트 3종 통과.
- 확인: `docs/tasks/06/08-context-memory-engine/T6-multi-context-inject.md`

## T7: Prompt Caching 및 비용·예산 추적 (`P-CORE-12`, D118)
- 단계: `ModelConfig` 캐싱/단가·`AgentSettings.max_cost` 설정 검증, `llm/client/body.rs` 100줄 책임 분리 + `caching.rs` 엔드포인트별 매핑, `Usage.cached_tokens` 파싱, 턴/세션 비용 계산·`max_cost` 차단·`GET /sessions/{id}/usage` 라우트.
- 테스트: `EndpointKind` 6종별 요청 본문 검증·`cached_tokens`/`timings.cache_n` 파싱·비용 계산·`max_cost` 차단·무단가 로컬 모델 통과 시험.
- DoD: AC 7 충족, Rust 게이트 3종 통과.
- 확인: `docs/tasks/06/08-context-memory-engine/T7-prompt-caching-cost-budget.md`

## T-FIN: 양쪽 OS 게이트 4종 · 전수 구조 점검 · 독립 리뷰 PASS
- 단계: Windows·WSL Rust 게이트 4종(`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo deny check`), 커밋 전 전체 변경 파일 100줄 트리거·타입/로직 분리·주석 전수 구조 점검, `parity-checklist.md`·`06-ui.md`·`PLAN.md` 연쇄 갱신, 독립 리뷰 PASS.
- 테스트: 양쪽 OS 전체 테스트 및 `cargo deny check` 종료 코드 0.
- DoD: AC 8 충족, 구조 점검 위반 0건, 독립 리뷰 PASS.
- 확인: `docs/tasks/06/08-context-memory-engine/T-FIN-structure-check.md`
