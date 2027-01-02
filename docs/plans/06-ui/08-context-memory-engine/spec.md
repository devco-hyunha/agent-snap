# 08-context-memory-engine 상세 명세

- 상위 문서: [plan.md](plan.md) · 작업 목록: [tasks.md](tasks.md)

## 1. 결정론적 세션 저널 (`JournalStore`, 결정 117)

- **저장 경로**: `<project>/.snap/sessions/<session_id>.journal.jsonl` (세션 `.jsonl` 옆 부속 저널).
- **추상화**: `JournalStore` 트레이트(`append`, `load_all`, `get_by_seq`)로 저장소를 분리해 추후 SQLite 등 교체 가능. 기본 구현은 `JsonlJournalStore`.
- **레코드 스키마(`JournalRow`)**:
  - `seq: u64` (1부터 단조 증가)
  - `turn: u32` (현재 턴 번호)
  - `kind: JournalKind` (`Prompt` | `Decision` | `Edit` | `ToolError` | `Index`)
  - `key: Option<String>` (오류 해소 판별용 키 또는 수정 파일 경로)
  - `resolved: bool` (같은 `key`에 더 늦은 성공이 있으면 해소 처리)
  - `body: String` (`redact_text` 2차 어림 가리기 적용된 원문. 런타임 키 목록 주입 기반 1차 가리기 `RecordRedactor` 통합은 이 작업 범위 밖)
- **크래시 복구**: `load_all`은 손상된 마지막 줄(불완전 JSON)을 건너뛰고 이전 유효 행까지 복구한다.

## 2. `<snap_state>` 상태 블록 렌더러

- **결정론 보장**: 시계·무작위 사용 금지. 동일 저널과 `current_turn`이면 항상 바이트 단위로 동일한 출력을 생성한다.
- **점수식**:
  - `weight`: `ToolError = 900`, `Decision = 700`, `Prompt = 500`, `Edit = 400`, `Index = 200`
  - `decay(age) = 0.25 + 0.75 * 2.0_f64.powf(-(age as f64) / 4.0)` (`age = current_turn.saturating_sub(row.turn)`)
  - `repeat_bonus = 1 + (repeat.max(1) as f64).log2().floor() as u32`
  - `score = weight * decay(age) / 1000.0 * repeat_bonus`
- **섹션 6종**: `last_request`(pinned), `open_errors`, `changed_files`, `decisions`, `earlier_requests`, `indexed_sources`.
  - 섹션당 후보 상한 85건, 전체 340건(초과 시 `seq` 낮은 것부터 제외, `last_request`는 영구 보존).
  - `open_errors`: `key`가 있고 더 늦은 해소 기록이 없는 항목만 유지.
  - `changed_files`: `key`(경로)당 마지막 `Edit` 1줄, 동일 경로 편집 횟수를 `repeat`로 합산.
- **예산 및 포인터 규칙**:
  - 전체 예산 `2048B`(태그·`more:` 줄 먼저 예약).
  - 줄 선택 우선순위: `ratio = score * 0.7_f64.powi(k) / bytes` (`k` = 해당 섹션 기선택 줄 수).
  - `640B` 초과 행은 본문 대신 `#<seq> (<bytes>B) ctx_resume(seq:<n>)` 포인터로 치환. **중간 절단 금지.**

## 3. 원문 회수 도구 (`ctx_search` · `ctx_resume`, 결정 117)

- **토크나이저**: ASCII 소문자화 + `snake_case`/`camelCase`/경로 구분자(`/`, `\`, `.`, `:`, `-`) 분할 + 한글 2글자(bigram) 생성.
- **BM25 + MMR**:
  - 표준 BM25(`k1 = 1.2`, `b = 0.75`)로 문서 점수 산출 후, 최소 점수 `5.0` 미만 제외.
  - MMR 재순위: `0.7 * relevance - 0.3 * max_token_overlap`.
  - 출력 예산 `2048B`. 초과 행은 건너뛰고 다음 작은 행을 재시도(중간 절단 금지).
- **도구 계약**:
  - `ctx_search`: 인자 `{ "query": string, "kind"?: string }`, `executes_writes = false`.
  - `ctx_resume`: 인자 `{ "seq": integer }`, `executes_writes = false`, `RESUME_CAP = 2048B` 초과 시 안내와 함께 구간 오프셋 지원.

## 4. 실제 LLM 핸드오프 요약 · SJC · 영속 · SSE 알림 (D71)

- **LLM 요약 호출**: `compact_session_turns`·`POST /sessions/{id}/compact`에서 실제 LLM 클라이언트로 5절 구조화 핸드오프 요약(`목표·결정·작업 상태·다음 행동·관련 파일`, 경로·명령·오류 원문 보존)을 생성한다.
- **경량 SJC (Source-Grounded Claim Verification)**:
  - 요약 본문에 등장하는 파일 경로·명령 조각·오류 코드 후보가 원본 대화에 실제 존재하는지 경량 대조.
  - 템플릿 5절 누락 또는 SJC 검증 실패·LLM 호출 실패 시 `<snap_state>` + 폴백 요약으로 안전하게 degrade하고 실패 이유를 알림에 기록.
- **세션 영속**: `AttemptState`와 `ConstraintRegistry`를 `<project>/.snap/sessions/<session_id>.compact.json`에 저장·복원해 프로세스 재시작·턴 전환에도 유지.
- **SSE 알림**: `LiveEvent::CompactNotice { summary_applied: bool, before_turns: usize, after_turns: usize, notices: Vec<String> }` 추가 및 서버·CLI 알림 폐기(`_`) 제거.

## 5. 임시 상태 문서 (D72) · 지시 파일 색인 서버 배선 (04-2)

- **임시 상태 문서**: `.snap/state.md` 단일 파일(`session/state/`). 압축 직전·턴/단계 완료·모델 교체 경계 시점에 자동 갱신하고, 세션 재개 시 존재하면 시스템 맥락 참고 블록으로 로드(파일과 실제가 다르면 실제 우선).
- **지시 파일 색인**: `instruction_index/{toggle, detect, reinject, preserve}`를 서버 턴 요청 경계에 연결해 2층 토글 상태 유지, mtime/해시 변경 감지, 압축 후 지시 파일 자동 재주입 수행.

## 6. 메모리 계층 (D73·D120) · 최상위 지시 (D74) · 세션 지목 (D69)

- **프로젝트별 메모리 경로(단일 정본)**: `memory_dir_for_project(config_home, project_root)` = `<config_home>/projects/<fnv1a64_16hex>/memory/` (결정 73 사용자 설정 홈 아래 프로젝트별 폴더 + 결정 52 FNV-1a 64비트 해시 16자리 규칙).
  - 기존 `memory_dir_in`은 제거하고 `memory_dir_for_project`로 단일 교체한다(`agent/memory/mod.rs` 재수출 포함).
  - 기존 호출부 `run/context_layers.rs`의 `&working_dir.join(".snap")` 오배선은 `config_dir()` + `working_dir` 기반 `memory_dir_for_project`로 교체하고, `tests/agent/memory/{body_load, index_load, paths}.rs`도 동일하게 갱신한다.
  - 기존 `.snap/memory` 자동 이관은 수행하지 않는다(실사용 이전 단계, 결정 73 정본 위치로 깨끗하게 전환).
- **메모리 도구 2종**:
  - `memory_write`: `{ "name": string, "content": string, "summary": string }`, `executes_writes = true`(승인 게이트 경유). 결정 30 비밀 조각 포함 시 거부, `AGENTS.md`와 핵심 문구 중복 시 경고 반환, `MEMORY.md` 색인 자동 갱신.
  - `memory_delete`: `{ "name": string }`, `executes_writes = true`.
- **사용자 지시 최상위 배치**: `assemble_top_first`를 서버·CLI 프롬프트 조립 경로에 연결.
- **세션 지목 호출 API (D69 단일 창구)**: 기존 세션 라우트에 쿼리만 추가한다(`GET /sessions?project=<경로>`, `GET /sessions/{id}?project=<경로>`). 다른 프로젝트 세션 접근 범위는 사용자가 지정한 프로젝트 경로 아래 `.snap/sessions/`로만 좁히며(그 밖은 거부), 세션 파일 경로를 직접 인자로 받는 창구는 두지 않는다.

## 7. 다종 `@` 컨텍스트 서버 주입 API (`P-CORE-11`, 결정 119)

- **`TurnRequestBody` 확장**: 기존 `context_files: Vec<String>` 호환을 유지하면서 `context_items: Vec<ContextItem>`(선택, 기본 빈 배열) 추가.
- **`ContextItem` 7종 (tagged enum `type`)**:
  - `folder { path }` — 프로젝트 경계 검증 후 깊이·항목 수 제한 트리/요약.
  - `diff { path? }` — 현재 git working tree/staged diff 발췌.
  - `symbol { query, path? }` — 기존 tree-sitter 심볼 탐색 결과 발췌.
  - `terminal { session_id?, tail_lines? }` — 최근 터미널 출력 스냅샷 발췌.
  - `url { url }` — 사용자 직접 명시 1회 허용(결정 119), `http`/`https`만 허용, 로컬·루프백·사설 IP(IPv4/IPv6) SSRF 차단, 기존 `webfetch` 타임아웃·바이트 상한 적용.
  - `rules { path? }` — 프로젝트 규칙 파일(`.snap/rules`·`AGENTS.md`) 발췌.
  - `session { session_id, project? }` — 지정 세션 최근 턴/요약 발췌(D69 범위 검증).
- **안전·예산**: 모든 항목에 비밀 가림(`redact_text`), 항목별 바이트 상한 + 전체 `@` 컨텍스트 총 바이트 상한 적용.

## 8. Prompt Caching · 비용 및 예산 추적 (`P-CORE-12`, 결정 118)

- **설정 확장 (`config/types.rs` · 검증)**:
  - `ModelConfig`: `prompt_caching: Option<bool>`, `input_cost_per_1m: Option<f64>`, `output_cost_per_1m: Option<f64>`, `cached_input_cost_per_1m: Option<f64>` (음수/NaN/무한대 거부).
  - `AgentSettings`: `max_cost: Option<f64>` (0 이하/NaN/무한대 거부).
- **요청 필드 매핑 (`llm/client/caching.rs`, `body.rs` 분리)**:
  - `prompt_caching == Some(true)`일 때만 `EndpointKind`별 분기:
    - `OpenAi`: 최상위 `prompt_cache_key` (세션/프로젝트 안정 키가 있을 때).
    - `OpenRouter`: 최상위 `cache_control: { "type": "ephemeral" }`.
    - `LlamaCpp`: 최상위 `cache_prompt: true`.
    - `Ollama` · `Vllm` · `LmStudio`: 확장 필드 미전송.
  - `prompt_caching == Some(false)`이고 `LlamaCpp`일 때만 `cache_prompt: false`.
- **응답 캐시 토큰 파싱 (`llm/delta/usage.rs`)**:
  - `Usage`에 `cached_tokens: Option<u64>` 추가.
  - `usage.prompt_tokens_details.cached_tokens` 1순위, 없으면 최상위 `timings.cache_n` 폴백.
- **비용·예산 집계 및 API**:
  - `turn_cost = ((prompt - cached) * input_rate + cached * cached_rate + completion * output_rate) / 1_000_000.0` (단가 미설정 시 `0.0`).
  - 세션 누적 비용을 기록하고 `max_cost` 설정 + 단가 존재 시 초과하면 턴 시작 전 예산 초과 오류(402/로케일 안내) 반환.
  - `GET /sessions/{id}/usage`로 세션 누적 토큰(`prompt`, `completion`, `cached`)·추정 비용·예산 상한 조회.
