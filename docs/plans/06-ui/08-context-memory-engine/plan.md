# 08-context-memory-engine: 컨텍스트 압축 엔진 · 다종 컨텍스트 주입 · 메모리 계층

- 상태: 완료 (2027-01-02 T1~T7·T-FIN 독립 리뷰 r2 PASS, 결정 117~120, Windows 게이트 4종·WSL 게이트 3종 통과)
- 상위 문서: [../../06-ui.md](../../06-ui.md) · 대조표: [../parity-checklist.md](../parity-checklist.md) · 상세 명세: [spec.md](spec.md) · 작업 목록: [tasks.md](tasks.md)
- 선행: `07-core-runtime-wiring` 완료 후 별도 브랜치(`feature/agent-context-memory-engine`)에서 착수
- 설계 정본: 결정 69·71·72·73·74·79·117~120 및 `.local/research/06-analysis/external/context-summary-design.md`

## 근거(선행 계획 잔여)

- 선행 계획 [`07-core-runtime-wiring`](../07-core-runtime-wiring/plan.md) 완료(PR #58 병합) 이후, [`parity-checklist.md`](../parity-checklist.md)에서 08에 배정한 `P-CORE-11`(다종 `@` 컨텍스트 서버 주입 API)·`P-CORE-12`(Prompt Caching 및 비용·예산 추적)과 04-2·06 감사에서 도출한 컨텍스트 압축·`<snap_state>`·`ctx_search`/`ctx_resume`·메모리 계층 정합화 7건을 합쳐 총 9개 항목을 이 계획에서 완결한다.

## 목적

기계적 문자열 절단 폴백(`template_summary_of`)을 제거하고, **결정론적 세션 저널 + `<snap_state>` 포인터 + 증거 회수(`ctx_search`/`ctx_resume`) + 실제 LLM 핸드오프 요약 + 메모리 계층 + 다종 `@` 컨텍스트 서버 주입 API + Prompt Caching·비용 추적**을 구축한다.

## 리서치 및 설계 근거

- **선행 리서치 계승 ([RESEARCH.md](../../../RESEARCH.md))**:
  - 04-2 컨텍스트 압축·메모리·지시 파일 색인 조사(결정 69·71·72·73·74·79): 2단 압축(가리기→요약), 제약 레지스트리 분리, 상태-증거 분리, 출처 검증(SJC) 경량 버전, `.snap/` 프로젝트별 단일 상태 문서, 사용자 설정 홈 아래 프로젝트별 메모리 분리.
  - 06 컨텍스트 압축·메모리 외부 알고리즘(`.local/research/06-analysis/external/context-summary-design.md`): `context-mode` 결정론적 점수 모델(`toolerr 900`, `decision 700`, `prompt 500`, `edit 400`, `index 200`, 반감기 4턴 감쇠, 반복 보너스), 6섹션·예산 2048B·640B 초과 포인터 치환(중간 절단 금지), BM25 + MMR(0.7/0.3, 최소 점수 5, 예산 2048B).
- **2027-01-02 착수 조사 ([RESEARCH.md](../../../RESEARCH.md), `.local/research/2027-01-02-08-prompt-caching.md`)**:
  - OpenAI(`prompt_cache_key`), OpenRouter(`cache_control: {"type":"ephemeral"}`), llama.cpp(`cache_prompt`), Ollama·vLLM·LM Studio(확장 요청 필드 미전송)별 보수적 매핑과 `usage.prompt_tokens_details.cached_tokens`(폴백 `timings.cache_n`) 방어적 파싱 확정(결정 118, 원문 프록시 차단으로 색인 확인 표기).

## 범위(In)

1. **결정론적 세션 저널 (`context-summary-design.md` 1단계, 결정 117)**: 이벤트 row(`prompt`/`decision`/`edit`/`toolerr`/`index`, 단조 `seq`)를 세션별 `.jsonl` 부속 저널로 기록하고 `JournalStore` 트레이트로 추상화.
2. **점수·감쇠 기반 `<snap_state>` 상태 블록 (`context-summary-design.md` 2단계)**: 점수 모델(반감기 4턴, 반복 보너스), 6섹션·예산 2048B, **중간 절단 금지**(640B 초과는 `#<seq> (<bytes>B) ctx_resume(seq:<n>)` 포인터 치환).
3. **원문 회수 도구 `ctx_search` / `ctx_resume` (`context-summary-design.md` 3단계 + D71 코어 3, 결정 117)**: 코드 식별자(`camelCase`/`snake_case`/경로)·한국어 2-gram 특화 토크나이저 기반 순수 Rust BM25 + MMR(0.7/0.3, 최소 점수 5, 예산 2048B) 회수 도구 및 `seq` 단건 복원 도구를 에이전트 도구로 등록.
4. **실제 LLM 핸드오프 요약 + SJC + 제약·백오프·알림 영속화 (D71)**: 2단 압축 실제 LLM 요약 호출(5절 `목표·결정·작업 상태·다음 행동·관련 파일` + 경로/명령/오류 원문 보존 + 경량 출처 검증 SJC, 실패 시 폴백), `AttemptState`·`ConstraintRegistry` 세션 영속, 압축 발생 SSE(`LiveEvent::CompactNotice`)·UI/CLI 알림(`_` 폐기 제거).
5. **임시 상태 문서 자동 갱신·로드 (D72)**: `.snap/` 단일 상태 문서를 경계 시점(압축 직전·단계 완료·모델 교체)에 자동 갱신하고 재개 시 로드.
6. **지시 파일 색인 2층 토글·mtime/해시 감지·압축 후 재주입 배선 (04-2)**: `instruction_index/{toggle.rs, detect.rs, reinject.rs, preserve.rs}`를 서버 런타임 요청 경계에 연결.
7. **메모리 계층 정합화 & 세션 지목 호출 (D73·D74·D69·D120)**: 설정 홈 아래 프로젝트별 해시 폴더로 메모리 경로 통일 + 승인 게이트 경유 메모리 쓰기/갱신 도구(`memory_write`·`memory_delete`, 비밀 조각 차단·`AGENTS.md` 중복 경고) 추가 + 사용자 지시 최상위 배치(`assemble_top_first`) 연결 + 같은/다른 프로젝트 세션 지목 호출 서버/API 경로 추가.
8. **다종 `@` 컨텍스트 서버 주입 API (`P-CORE-11`, 결정 119)**: `TurnRequestBody`를 파일·이미지 전용에서 확장해 `@folder`·`@diff`·`@symbol`·`@terminal`·`@url`(1회 사용자 명시 허용 + SSRF 차단)·`@rules`·`@session` 안전 검증·예산 상한 적용 본문 주입 경로 구축.
9. **Prompt Caching & 비용·예산 추적 (`P-CORE-12`, 결정 118)**: `EndpointKind`별 보수적 캐싱 요청 필드 매핑(`prompt_caching` 설정 토글), `Usage.cached_tokens` 방어적 파싱, `ModelConfig` 선택 단가 및 턴/세션 비용·예산 상한(`max_cost`) 추적 API 추가.

## 비범위(Out)

- `+ 컨텍스트` / `@` 멘션 7종 UI 및 일상 UX 마감(`maintenance/06/ux-parity/`).
- Hindsight observation 통합(cosine 0.97) 등 다중 세션 장기 학습 고도화(`12-next-gen` 후보).
- `snap ui` 통합·음성·A2UI(`09-integration`~`11-a2ui`).

## 착수 전 점검 항목 표

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `harness/HARNESS.md` · `harness/profiles/cloud.md` | 5절 승인·안전 6원칙, Tier 2/3 분기 | 기획·점검표 승인 전 코드 미작성, T-FIN 독립 리뷰 필수 | 확인 (2027-01-02) | 해당 없음 |
| `harness/PROJECT_RULES.md` | 100줄 트리거(빈 줄 포함)·타입/로직 분리·`consts`/`locale`·OS 양쪽 게이트·결정 43 | 기존 `compact/pipeline.rs`(빈 줄 포함 105줄)·`llm/client/body.rs`(빈 줄 포함 164줄) 등 수정 시 책임 분리 병행 | 확인 (2027-01-02) | 해당 없음 |
| `docs/DECISIONS.md` (D69·D71~D74·D79) | 2단 압축·제약 레지스트리·상태-증거 분리·`.snap/` 단일 상태 문서·메모리 분리·임계치 90% 클램프 | `memory/paths.rs`가 단일 경로라 프로젝트별 해시 폴더로 통일, 메모리 쓰기 도구 승인 정책 확정 | 확인 (2027-01-02) | 결정 120 |
| `context-summary-design.md` · `docs/RESEARCH.md` | 결정론적 저널·`<snap_state>` 2048B·640B 포인터·BM25+MMR | `.jsonl` 부속 저널 + 순수 Rust 코드/한국어 특화 BM25+MMR + `JournalStore` 트레이트 분리 확정 | 확인 (2027-01-02) | 결정 117 |
| `docs/plans/06-ui/parity-checklist.md` · `2027-01-02-08-prompt-caching.md` | `P-CORE-11`(다종 `@` 서버 주입), `P-CORE-12`(Prompt Caching·비용 추적) | `@url` 1회 사용자 명시 허용(+SSRF 차단), `EndpointKind`별 보수적 캐싱 필드 매핑 + 선택 단가/`max_cost` 확정 | 확인 (2027-01-02) | 결정 118·119 |

## 작업계획

| 작업 | 범위 | 금지 | 산출물 | 검증 명령 |
|---|---|---|---|---|
| T1 | 세션 저널(`JournalStore` 트레이트·`.jsonl` 구현·단조 `seq`·크래시 복구) + `<snap_state>` 점수·감쇠·6섹션 2048B 렌더러(640B 초과 포인터, 중간 절단 금지) | 신규 외부 크레이트 도입, 중간 절단, 시계/무작위 비결정 출력 | `crates/snap-core/src/context/journal/`, `context/state_block/`, 단위 시험 | Rust 게이트 3종 + `context` 시험 |
| T2 | 순수 Rust 코드/한국어 특화 토크나이저 BM25+MMR(`0.7/0.3`, 최소 점수 5, 예산 2048B) + `ctx_search`·`ctx_resume` 도구 구현 및 레지스트리 등록 | SQLite/외부 검색 크레이트 도입, 예산 초과 행 강제 절단 | `crates/snap-core/src/context/recall/`, `tools/ctx_search.rs`, `tools/ctx_resume.rs`, 도구 등록 | Rust 게이트 3종 + `context`/`tools` 시험 |
| T3 | 실제 LLM 핸드오프 요약 호출(실패 시 폴백)·경량 SJC·`AttemptState`/`ConstraintRegistry` 세션 영속·`LiveEvent::CompactNotice` SSE 발행·`compact/pipeline.rs` 100줄 분리 | 기계적 절단(`template_summary_of`)을 정상 경로로 사용, 비밀 조각 노출, 알림 `_` 폐기 | `agent/chat/compact/`, `server/listener/routes/compact.rs`, `server/stream/live_contract.rs` | Rust 게이트 3종 + `compact`/`server` 시험 |
| T4 | `.snap/` 단일 상태 문서(D72) 경계 시점(압축 직전·단계 완료·모델 교체) 자동 갱신·재개 로드 + `instruction_index/{toggle,detect,reinject,preserve}` 서버 요청 경계 배선 | 편집마다 상태 문서 과다 갱신, 지시 파일 원문 요약 압축 | `session/state/`, `agent/instruction_index/`, `server/session/turn_run*.rs` | Rust 게이트 3종 + `state`/`instruction_index` 시험 |
| T5 | `memory/paths.rs` 프로젝트별 해시 경로 통일(D73) + 승인 게이트 경유 `memory_write`/`memory_delete`(D120, 비밀 차단·중복 경고) + `assemble_top_first`(D74) 배선 + 같은/다른 프로젝트 세션 지목 호출 서버 API(D69) | 승인 게이트 우회, 비밀 조각 저장, 지정 프로젝트 밖 임의 경로 세션 열기 | `agent/memory/`, `tools/memory_*.rs`, `server/session/`, `server/listener/routes/` | Rust 게이트 3종 + `memory`/`session` 시험 |
| T6 | 다종 `@` 컨텍스트 서버 주입 API(`P-CORE-11`, D119): `TurnRequestBody` 확장 + `@folder`·`@diff`·`@symbol`·`@terminal`·`@url`(1회 허용+SSRF 차단)·`@rules`·`@session` 검증·예산 상한 주입 | 사설/로컬 IP SSRF 허용, `.env`/`.git` 비밀 파일 노출, 예산 없는 무제한 주입 | `server/session/turn_body_types.rs`, `server/session/context_inject/` | Rust 게이트 3종 + `server` 통합 시험 |
| T7 | Prompt Caching & 비용·예산 추적(`P-CORE-12`, D118): `EndpointKind`별 캐싱 필드 매핑·`llm/client/body.rs` 100줄 분리·`Usage.cached_tokens` 파싱·`ModelConfig` 선택 단가/`max_cost`·턴/세션 비용 집계 API | 미지원 로컬 서버에 캐시 확장 필드 전송(400 유발), 단가 미설정 로컬 모델 차단 | `config/`, `llm/client/`, `llm/delta/usage.rs`, `session/cost*`, `server/listener/routes/` | Rust 게이트 3종 + `client`/`config`/`server` 시험 |
| T-FIN | Windows·WSL Rust 게이트 4종(`cargo deny check` 포함) + 프론트 게이트(UI 변경 시) + 전수 구조 점검 표(100줄 트리거·타입 분리·주석) + 독립 리뷰 PASS | 대상 축소, 미측정 항목 생략 | `docs/tasks/06/08-context-memory-engine/T-FIN-structure-check.md`, `docs/reviews/06/` | Windows·WSL 게이트 4종 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/tasks/06/08-context-memory-engine/T1-journal-state-block.md` | T1 결정론적 세션 저널 및 `<snap_state>` 렌더러 | 완료 |
| `docs/tasks/06/08-context-memory-engine/T2-ctx-recall-tools.md` | T2 BM25+MMR 회수 및 `ctx_search`/`ctx_resume` 도구 | 완료 |
| `docs/tasks/06/08-context-memory-engine/T3-llm-compact-sjc-sse.md` | T3 실제 LLM 핸드오프 요약·SJC·제약 영속·SSE 알림 | 완료 |
| `docs/tasks/06/08-context-memory-engine/T4-state-doc-index-wiring.md` | T4 임시 상태 문서·지시 파일 색인 서버 배선 | 완료 |
| `docs/tasks/06/08-context-memory-engine/T5-memory-top-session-address.md` | T5 메모리 경로/쓰기 도구·사용자 지시 최상위·세션 지목 API | 완료 |
| `docs/tasks/06/08-context-memory-engine/T6-multi-context-inject.md` | T6 다종 `@` 컨텍스트 서버 주입 API (`P-CORE-11`) | 완료 |
| `docs/tasks/06/08-context-memory-engine/T7-prompt-caching-cost-budget.md` | T7 Prompt Caching 및 비용·예산 추적 (`P-CORE-12`) | 완료 |
| `docs/tasks/06/08-context-memory-engine/T-FIN-structure-check.md` | T-FIN 양쪽 OS 게이트 4종·전수 구조 점검·독립 리뷰 | 완료 |

## AC (인수 조건)

1. **결정론적 저널·`<snap_state>`**: Given 동일 세션 이벤트(`prompt`/`decision`/`edit`/`toolerr`/`index`)가 기록됐을 때, When `<snap_state>`를 렌더하면, Then 동일 입력에 항상 동일 바이트가 생성되고 2048B 예산 내에서 6섹션이 점수·감쇠 순으로 배치되며 640B 초과 항목은 중간 절단 없이 `#<seq> (<bytes>B) ctx_resume(seq:<n>)` 포인터로 치환된다.
2. **원문 회수 도구**: Given 저널에 한국어·코드 식별자(`camelCase`/`snake_case`/경로)가 기록됐을 때, When 에이전트가 `ctx_search` 또는 `ctx_resume`을 호출하면, Then BM25+MMR(0.7/0.3, 최소 점수 5, 예산 2048B) 상위 결과 또는 지정 `seq` 원문이 반환된다.
3. **실제 LLM 요약·SJC·영속·SSE**: Given 세션 컨텍스트가 압축 임계치(D79)를 넘거나 `/compact`가 호출됐을 때, When 2단 압축이 실행되면, Then 실제 LLM으로 5절 구조화 핸드오프 요약을 생성하고 경량 SJC를 검증(실패 시 폴백)하며 `AttemptState`·`ConstraintRegistry`가 세션에 영속되고 `LiveEvent::CompactNotice`가 스트림에 발행된다.
4. **상태 문서·지시 색인 배선**: Given 압축·단계 완료·모델 교체 경계와 프로젝트 지시 파일 변경이 발생할 때, When 서버 턴이 실행되면, Then `.snap/` 단일 상태 문서가 자동 갱신·재개 로드되고 `instruction_index` 2층 토글·mtime/해시 감지·압축 후 재주입이 동작한다.
5. **메모리·최상위 지시·세션 지목**: Given 프로젝트 메모리 기록과 다른 프로젝트 세션 조회 요청이 들어올 때, When 도구·API가 실행되면, Then 메모리는 설정 홈 프로젝트별 해시 폴더에 승인 게이트·비밀 차단·중복 경고를 거쳐 저장되고, 사용자 지시가 최상위(`assemble_top_first`)에 배치되며, 지정된 프로젝트 경로 범위 내에서만 세션 지목 호출이 허용된다.
6. **다종 `@` 서버 주입 (`P-CORE-11`)**: Given `TurnRequestBody`에 `@folder`·`@diff`·`@symbol`·`@terminal`·`@url`·`@rules`·`@session` 항목이 포함됐을 때, When 서버 턴이 준비되면, Then 경로 경계·비밀 파일 차단·`@url` SSRF 차단 및 바이트 예산 상한을 거쳐 프롬프트에 안전하게 주입된다.
7. **Prompt Caching·비용 추적 (`P-CORE-12`)**: Given `prompt_caching` 설정과 선택적 모델 단가·`max_cost`가 주어졌을 때, When LLM 요청·응답이 오가면, Then `EndpointKind`별 허용 필드만 전송되고 `cached_tokens`가 파싱되며 턴/세션 비용이 집계되고 `max_cost` 초과 시 요청이 차단·안내된다(단가 미설정 로컬 모델은 비용 0·차단 없음).
8. **전체 검증**: Windows·WSL Rust 게이트 4종(`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo deny check`), T-FIN 전수 구조 점검(위반 0건) 및 독립 리뷰 PASS를 달성한다.

## 시험 계획

- 단위 시험: 저널 append·크래시 마지막 줄 복구, `<snap_state>` 결정론·감쇠/반복 점수·640B 포인터·2048B 상한, 코드/한국어 토크나이저 BM25+MMR, 경량 SJC 통과/실패 폴백, `AttemptState`/`ConstraintRegistry` 영속, 프로젝트별 메모리 해시 경로·비밀 차단·중복 경고, 다종 `@` 주입기별 경계·SSRF 차단·예산, `EndpointKind`별 캐싱 필드·`cached_tokens` 파싱·비용/예산 계산.
- 통합 시험: 모의 서버 대상 실제 LLM 요약 호출·`LiveEvent::CompactNotice` SSE 발행·상태 문서 경계 갱신·`instruction_index` 재주입·세션 지목 API·`TurnRequestBody` 다종 `@` 주입·`max_cost` 초과 차단.
- 양쪽 OS 검증: Windows + WSL(`wsl -d Ubuntu -- bash -lc`) Rust 게이트 4종.

## 문서 영향 (연쇄 반영 목록)

- `docs/DECISIONS.md` (결정 117~120 반영 완료)
- `docs/RESEARCH.md` (Prompt Caching 조사 반영 완료)
- `docs/plans/06-ui/parity-checklist.md` (완료 시 `P-CORE-11`·`P-CORE-12` 상태 `완료` 갱신)
- `docs/plans/06-ui.md` · `docs/PLAN.md` (완료 시 08 상태 갱신)

## 리스크

- **기존 100줄 초과 파일**: 오버레이 100줄 트리거(빈 줄 포함) 기준 `compact/pipeline.rs`(105줄)·`llm/client/body.rs`(164줄) 등 수정 대상이 이미 100줄을 넘음 → T3·T7 착수 시 하위 책임 분리부터 함께 처리해 T-FIN 위반 0건 유지.
- **실제 LLM 요약 지연·실패**: 로컬 소형 모델이 5절 템플릿을 못 맞추거나 응답이 늦을 수 있음 → 타임아웃·검증 실패 시 결정론적 `<snap_state>` + 폴백 요약으로 안전하게 degrade.
- **다종 `@` 컨텍스트 토큰 폭발**: 여러 `@` 항목이 동시에 들어오면 컨텍스트 창을 넘길 수 있음 → 항목별 상한과 전체 `@` 컨텍스트 총 바이트 상한을 함께 적용.

## DoD

- AC 1~8 전부 충족.
- Windows·WSL Rust 게이트 4종 통과.
- `parity-checklist.md`의 `P-CORE-11`·`P-CORE-12` 상태 `완료` 갱신.
- T-FIN 전수 구조 점검 위반 0건 및 독립 리뷰 PASS.
