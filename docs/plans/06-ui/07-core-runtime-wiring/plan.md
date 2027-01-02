# 07-core-runtime-wiring: 코어 런타임 프롬프트 · 설정 · 도구 · 감시 배선 복구

- 상태: 완료 (2027-01-02 T1~T6·T-FIN 독립 리뷰 PASS, Windows·WSL·UI 게이트 통과)
- 상위 문서: [../../06-ui.md](../../06-ui.md) · 대조표: [../parity-checklist.md](../parity-checklist.md) · 상세 명세: [spec.md](spec.md) · 작업 목록: [tasks.md](tasks.md)
- 선행: `06-ux-polish` 완료 (선행 잔여 3건: CORS·포트·Dev 토큰·동등성 문서 정합 포함)

## 근거(선행 계획 잔여)

- 선행 계획 `06-ux-polish`의 [`tasks.md`](../06-ux-polish/tasks.md) `## 잔여` 절에서 인계한 보강 3건(CORS·포트 정합, Dev 토큰 처리, 타 코딩 에이전트 동등성 대조표 `parity-checklist.md` 및 문서 충돌 5건 정합)을 이 계획에서 함께 수용해 T-FIN 전수 구조 점검·게이트 검증까지 함께 마감한다.

## 목적

01~06 전수 감사와 타 코딩 에이전트 동등성 감사에서 확인된 **코어 런타임 미연결·반쪽 배선·도구 견고성 결함 23건(`P-CORE-01`~`10`, `P-UI-13`)**을 실제 끝단(서버·CLI·UI)까지 복구해, 에이전트가 코딩 작업을 안정적으로 수행하고 설정·도구·감시·훅이 설계대로 작동하게 한다.

## 리서치 및 설계 근거

- **선행 리서치 계승 ([RESEARCH.md](../../../RESEARCH.md))**:
  - 03 도구·호출 형식·승인·LSP·MCP(`arXiv 2405.15793`, `2609.07370`, `2604.27296`, `2603.27277`, `rmcp`·자체 최소 LSP 클라이언트·`rquickjs` 결정 25·28·31·55·57·64·68).
  - 05 감시·교정 논문군(온도 방향 상충, DRY 구조적 반복 사각지대, 롤백-재실행 45% vs 재표본화 16%, 스텝당 1ms 미만).
  - 06 18종 에이전트 런타임·프롬프트·UI 비교 분석(`.local/research/06-analysis/`).
- **2027-01-02 착수 조사 ([RESEARCH.md](../../../RESEARCH.md))**:
  - `jsonschema`(MIT, MSRV 1.85+): MCP 외부 서버의 임의 Draft 7/2020-12 JSON Schema를 안정 검증하기 위해 `default-features = false`로 도입해 `resolve-http`(SSRF·`reqwest`/`aws-lc-rs`)·`resolve-file`·`idna` 의존을 제거(결정 114). 전이 의존은 `cargo deny check`로 최종 검증.
  - `arXiv:2610.14224`(Harness²): 프롬프트·가드레일 외부 파일 모듈화 방향만 색인 확인(프록시 제한으로 PDF 원문 미열람 → 정량 수치 미인용). 탐색 순서는 `.snap/` → `config_dir` → 내장 기본값 폴백으로 확정(결정 116).

## 범위(In)

### A. 런타임 프롬프트 · 외부 파일 분리 · 규칙 계층 (T1)
1. **런타임 시스템 프롬프트 정식 개편**: 1문장 스모크 `SYSTEM_NORMS` 교체 → 기본 코딩 에이전트 행동 지침(탐색→수정→검증·도구/안전 원칙) + **Build / Plan 모드별 전용 프롬프트** + OS·작업폴더 주입 + 항목별/전체 바이트 예산 제한 + 첫 턴 동결.
2. **`prompts/`·`rules/` 외부 설정 파일 분리 (결정 116)**: 시스템 프롬프트·도구 설명·감시 규칙 외부 파일 로더 구현(`.snap/prompts|rules` → `config_dir/prompts|rules` → 내장 기본값 폴백).
3. **`AGENTS.md` 조상 방향 계층 읽기 서버 배선 (04-1)**: `run/request.rs` 단일 루트 읽기를 `project/hierarchy.rs` 계층 합본 조립으로 교체.

### B. 프로토콜 · 모델 설정 · `/settings` · 사이드 채팅 (T2)
4. **OpenAI `tool_calls` · `tool_call_id` 프로토콜 정식 직렬화 (`P-CORE-01`)**: `ChatMessage`에 `tool_calls` 배열과 `tool_call_id` 필드를 정식 직렬화.
5. **모델 설정 전 필드 실전달 (D25, `P-CORE-02`)**: `ModelConfig.tool_call_form`(`text`/`auto`)·`sampling`·`max_tool_rounds`·`reasoning`·`extra`를 `LoopRequest`와 `ChatRequest`에 실제 대입.
6. **`snap run` 단발 실행 `model_id` 빈 문자열 버그 수정 (`P-CORE-03`)**: `run/once.rs`에서 `request.model_id` 대입 누락 복구.
7. **`/settings` 경로 정합화 & 런타임 반영 (D104)**: `project_dir/snap.jsonc` 오배선 → `config_dir` 정본 수정 + 저장 시 실행 중 서버 설정 즉시 반영.
8. **사이드 채팅 비동기화 & 모델 반영**: `prepare()` 블로킹 호출 → `prepare_async()` 전환 + 선택 모델 전달.

### C. 멀티모달 읽기 · `ask_user` · 도구 토글 · `execute` 개방 (T3)
9. **`read_file` 매직 시그니처 이미지 판별 및 멀티모달 이미지 첨부 (D84)**: `png`/`jpeg`/`gif`/`webp` 매직 바이트 판별, 5MiB 상한(초과 시 미첨부+안내), 멀티모달 이미지 블록 반환.
10. **`ask_user` 실제 대화형 질의/응답 연결 (`P-UI-13`)**: 에코 스텁(`success(question)`) 제거 → `ApprovalCard(kind="question")` 서버 대기·회신 연결.
11. **선택 도구 그룹 설정 토글 (`P-UI-13`)**: 심볼 7종·웹 3종·`execute` 활성화 설정을 서버 `/settings` 및 UI 설정 화면에 노출.
12. **`execute` 브리지 쓰기·명령 5종 개방 (D68·D115)**: 읽기 전용 4종 고정 해제 → `write_file`·`edit_file`·`delete_file`·`move_file`·`run_command` 개방(전부 기존 승인 게이트 경유).

### D. 파일·검색·실행 도구 견고성 & 스키마·승인 매칭 (T4)
13. **`run_command` 실패 시 출력 상한(D28) 일관 적용 (`P-CORE-04`)**: 비정상 종료 시에도 8,192자 상한 절단 적용.
14. **도구 인자 JSON 스키마 일괄 검증 (D114, `P-CORE-05`)**: `jsonschema`(`default-features = false`)로 `Tool::schema()` 기반 검증을 내장·MCP 도구 실행 경계에 일괄 적용.
15. **승인 규칙 `resource` 명령·경로 매칭 (`P-CORE-07`)**: 도구 이름뿐 아니라 실행 명령 문자열·파일 경로까지 규칙 매칭 지원.
16. **파일 편집·검색 도구 견고성 보강 (`P-CORE-08·09`)**: `edit_file` 다중 편집·`replace_all`·들여쓰기 완화 매칭·Read-before-edit(mtime 검사)·`ToolNoticeDetail.diff` 미리보기, `delete_file`·`move_file` 도구 추가, `grep` `-i`/glob/문맥 줄(`-C`)/파일명만 출력 및 `glob` mtime 정렬.

### E. LSP 세션 캐시·자동 진단 · MCP 확장 · 체크포인트 (T5)
17. **`file_diagnostics` LSP 세션 단위 재사용·종료 + 편집 직후 자동 진단 (D57·D113, `P-CORE-10`)**: 호출마다 spawn→kill 제거 → 세션 단위 LSP 프로세스 캐시·재사용 및 세션 종료 시 정리 + `write_file`/`edit_file` 직후 3초 타임아웃 오류 자동 첨부(미설치 시 무음 건너뜀).
18. **MCP `stdio` `args`·`env`·원격 `headers` + 공유용 `export` & 프로젝트 선언 파일 로드 (D64, `P-CORE-06`)**: 실전 MCP 서버 구동 지원, 공유 서버 export(비밀 값 제외) 및 프로젝트 MCP 선언 파일 읽기 추가.
19. **체크포인트 격리 & 그림자 git 기반 선택 복원 (D31·D111, `P-UI-13`)**: 전역 `DEFAULT_CHECKPOINTS` static 제거 + 그림자 git 커밋 기준 목록 조회·선택 턴 복원.

### F. 감시 · 교정 · 훅 실배선 (T6)
20. **감시·교정 루프 실배선 버그 수정 (05)**: `ToolRepeatMonitor` 턴 전체 수명 유지(라운드 리셋 제거) + `detect-only` 도구 감지 결과 발행 + 교정 결과(`Applied`/`LimitExceeded`) SSE 구분 + UI 감시 모드 설정 토글(`P-UI-13`).
21. **에이전트 작성 문서(`write_file`/`edit_file`) 자동 감시·교정 배선 (05 AC 6)**: 에이전트가 쓰는 파일 본문도 자동 감시·교정 루프에 연결.
22. **언어 혼동·반복 교정 전략 보완 (05 논문군)**: 사문 `repetition_penalty` 실배선 + `frequency_penalty`/`presence_penalty`/`logit_bias`/DRY 샘플러(서버 지원 시)·사고 예산 상한·CUSUM 반복 감지기 보완.
23. **훅 재귀 방지 & 이벤트 5종 완성 (D55)**: `retry_chain_active` 실배선 + 누락 이벤트(`Stop`/`SessionStart`/`SessionEnd`) 연결.

## 비범위(Out)

- 컨텍스트 압축 엔진·`<snap_state>`·`ctx_search`/`ctx_resume`·다종 `@` 컨텍스트 서버 주입·메모리 재구축(`08-context-memory-engine/`).
- UI 동등성 마감(`maintenance/06/ux-parity/`).
- `snap ui` CLI 통합·런타임 다국어 전환·멀티 워크스페이스 실전환·터미널 다중 탭(`09-integration/` 이후).

## 착수 전 점검 항목 표

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `harness/HARNESS.md` · `harness/profiles/cloud.md` | 5절 승인·안전 6원칙, Tier 2/3 분기 | 기획·점검표 승인 전 코드 미작성, T-FIN 독립 리뷰 필수 | 확인 (2027-01-02) | 해당 없음 |
| `harness/PROJECT_RULES.md` | 100줄 트리거·타입/로직 분리·`consts`/`locale`·OS 양쪽 게이트·결정 43 | 신규/수정 `.rs` 100줄 기준 엄수, 도구 1종당 파일 1개, 미커밋 분과 07 완료 시 함께 커밋 | 확인 (2027-01-02) | 해당 없음 |
| `docs/DECISIONS.md` (D57) | `file_diagnostics` 호출형 온디맨드 LSP | 편집 후 자동 진단(Diagnostics-on-Edit) 추가 시 D57 확장 필요 → LSP 설치 시 3초 타임아웃 오류만 자동 첨부, 미설치 시 무음 건너뜀 확정 | 확인 (2027-01-02) | 결정 113 |
| `docs/DECISIONS.md` (D4·D26) · `docs/RESEARCH.md` | 도구 인자 스키마 검증 방식 | `jsonschema` 크레이트 `default-features = false` 도입 확정(`resolve-http`/`file`/`idna` 제거, `cargo deny check` 전이 의존 검증 필수) | 확인 (2027-01-02) | 결정 114 |
| `docs/DECISIONS.md` (D68) | `execute` 브리지 쓰기·명령 개방 범위 | `write_file`·`edit_file`·`delete_file`·`move_file`·`run_command` 5종 전체 개방(기존 승인 게이트 경유) 확정 | 확인 (2027-01-02) | 결정 115 |
| `docs/RESEARCH.md` (Harness² 색인 확인) | 외부 `prompts/`·`rules/` 파일 탐색 우선순위 | 프로젝트 `.snap/prompts\|rules` → 사용자 `config_dir/prompts\|rules` → 내장 기본값 폴백 확정 | 확인 (2027-01-02) | 결정 116 |
| `docs/plans/06-ui/parity-checklist.md` | `P-CORE-01`~`10`, `P-UI-13` | 07 배정 11개 항목이 T1~T6에 1:1 매핑되도록 `spec.md`·`tasks.md` 구성 | 확인 (2027-01-02) | 해당 없음 |

## 작업계획

| 작업 | 범위 | 금지 | 산출물 | 검증 명령 |
|---|---|---|---|---|
| T1 | 시스템 프롬프트(Build/Plan·OS/작업폴더·예산·첫 턴 동결), `prompts/`·`rules/` 외부 로더, `AGENTS.md` 계층 서버 배선 | 1문장 스모크 잔존, 예산 없는 무제한 주입 | `agent/prompt*`, `agent/project/`, `run/request.rs`, 단위/통합 시험 | Rust 게이트 3종 + `agent` 시험 |
| T2 | OpenAI `tool_calls`/`tool_call_id` 직렬화, `ModelConfig` 전 필드 전달, `snap run model_id`, `/settings` `config_dir` 정합·런타임 반영, 사이드 채팅 비동기화 | `project_dir/snap.jsonc` 오배선, 블로킹 `prepare()` 잔존 | `llm/client/body.rs`, `run/once.rs`, `server/session/routes_settings.rs`, `server/side/run.rs` | Rust 게이트 3종 + `client`/`server` 시험 |
| T3 | `read_file` 이미지 매직바이트·멀티모달(D84), `ask_user` 대화형 대기/회신, 도구 그룹 토글(서버+UI), `execute` 5종 개방(D115) | 승인 게이트 우회, 5MiB 초과 이미지 첨부 | `tools/read.rs`, `tools/ask_user/`, `tools/execute/allowlist.rs`, 설정 UI 토글 | Rust 게이트 3종 + 프론트 lint/build |
| T4 | `run_command` 실패 8,192자, `jsonschema` 일괄 검증(D114), 승인 `resource` 명령/경로 매칭, `edit_file` 보강·`delete_file`·`move_file`·`grep`/`glob` 옵션 | `jsonschema` 기본 feature(`resolve-http`) 활성화, `.git`/비밀 파일 쓰기·삭제 허용 | `Cargo.toml`, `tools/validate/`, `tools/approval/`, `tools/edit/`, `tools/delete.rs`, `tools/move_file.rs`, `tools/grep.rs`, `tools/glob.rs` | Rust 게이트 4종(`cargo deny check` 포함) |
| T5 | LSP 세션 단위 캐시·종료 정리 + 편집 후 자동 진단(D113), MCP `args`/`env`/`headers`·`export`·프로젝트 로드(D64), 체크포인트 격리·그림자 git 선택 복원(D31·D111) | 전역 `DEFAULT_CHECKPOINTS` static 잔존, MCP export에 비밀 값 포함 | `tools/symbol/lsp/`, `tools/mcp/`, `tools/checkpoint/`, `server/session/` | Rust 게이트 3종 + `symbol`/`mcp`/`checkpoint` 시험 |
| T6 | 감시·교정 루프 실배선(턴 수명·`detect-only`·교정 SSE·모드 토글), 작성 문서 자동 감시, 반복 교정 전략(`repetition_penalty`·CUSUM 등), 훅 5종·`retry_chain_active` | 라운드별 `ToolRepeatMonitor` 리셋, 무한 재귀 훅 | `monitor/`, `tools/hooks/`, `server/session/live_wiring/`, UI 감시 토글 | Rust 게이트 3종 + 프론트 lint/build |
| T-FIN | Windows·WSL Rust 게이트 4종 + 프론트 게이트 + 전수 구조 점검(선행 잔여 3건: CORS·포트·Dev 토큰·동등성 문서 포함, 100줄 트리거·타입 분리·주석) + 독립 리뷰 PASS | 대상 축소, 미측정 항목 생략 | `docs/tasks/06/07-core-runtime-wiring/T-FIN-structure-check.md`, `docs/reviews/06/` | Windows·WSL 게이트 4종 + `npm run lint && npm run build` |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/tasks/06/07-core-runtime-wiring/T1-prompt-rules-hierarchy.md` | T1 프롬프트·외부 로더·AGENTS.md 계층 | 완료 |
| `docs/tasks/06/07-core-runtime-wiring/T2-protocol-config-settings-side.md` | T2 프로토콜·모델 설정·`/settings`·사이드 채팅 | 완료 |
| `docs/tasks/06/07-core-runtime-wiring/T3-multimodal-ask-user-execute.md` | T3 이미지 읽기·`ask_user`·도구 토글·`execute` 개방 | 완료 |
| `docs/tasks/06/07-core-runtime-wiring/T4-tools-schema-approval-robustness.md` | T4 스키마 검증·승인 매칭·파일/검색 도구 견고성 | 완료 |
| `docs/tasks/06/07-core-runtime-wiring/T5-lsp-mcp-checkpoint.md` | T5 LSP 캐시/자동 진단·MCP 확장·체크포인트 격리 | 완료 |
| `docs/tasks/06/07-core-runtime-wiring/T6-monitor-correction-hooks.md` | T6 감시·교정 루프·문서 감시·훅 5종 | 완료 |
| `docs/tasks/06/07-core-runtime-wiring/T-FIN-structure-review.md` | T-FIN 양쪽 OS 게이트·구조 점검(선행 잔여 3건 포함)·독립 리뷰 | 완료 |

## AC (인수 조건)

1. **프롬프트·규칙 계층**: Given Build/Plan 모드 및 `.snap/prompts`·상위 `AGENTS.md`가 존재할 때, When 세션을 시작하면, Then 모드별 시스템 프롬프트·OS/작업폴더·조상 계층 `AGENTS.md`가 바이트 예산 안에서 조립되고 첫 턴 이후 동결된다.
2. **프로토콜·설정·사이드 채팅**: Given OpenAI 도구 호출 대화와 `ModelConfig` 전 필드가 설정됐을 때, When 서버·`snap run`·사이드 채팅을 실행하면, Then `tool_calls`/`tool_call_id`·`sampling`·`reasoning`·`extra`·`model_id`가 누락 없이 전송되고 `/settings`는 `config_dir/snap.jsonc`를 수정해 실행 중 서버에 즉시 반영한다.
3. **멀티모달·질의·도구 개방**: Given 이미지 파일·`ask_user` 호출·`execute` 쓰기 스크립트가 실행될 때, When 도구가 동작하면, Then 5MiB 이하 이미지는 멀티모달 블록으로 반환되고 `ask_user`는 UI `ApprovalCard(kind="question")` 응답을 대기·수신하며 `execute` 쓰기/명령 5종은 승인 게이트를 거쳐 실행된다.
4. **도구 견고성·스키마·승인**: Given 잘못된 도구 인자·실패하는 긴 `run_command`·경로/명령 승인 규칙·다중 편집 요청이 들어올 때, When 도구가 실행되면, Then `jsonschema` 검증 오류·8,192자 상한 절단·`resource` 패턴 매칭·`edit_file` 다중/완화/mtime/diff 및 `delete_file`·`move_file`·`grep`/`glob` 옵션이 모두 설계대로 동작한다.
5. **LSP·MCP·체크포인트**: Given 동일 세션에서 반복 파일 편집·MCP `args`/`env`/`headers` 서버·멀티 세션 체크포인트가 사용될 때, When 도구가 실행되면, Then LSP 프로세스가 세션 단위로 재사용·종료 정리되고 편집 직후 3초 내 오류만 자동 첨부되며 MCP 공유 `export`/로드와 세션 격리 그림자 git 선택 복원이 동작한다.
6. **감시·교정·훅**: Given 도구 반복·문서 작성 언어 혼동·훅 5종 설정이 주어졌을 때, When 턴이 실행되면, Then `ToolRepeatMonitor`가 턴 전체 수명으로 반복을 감지하고 `write_file`/`edit_file` 본문 감시·교정 SSE 구분·`retry_chain_active` 재귀 방지 및 훅 5종이 동작한다.
7. **전체 검증**: Windows·WSL Rust 게이트 4종(`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo deny check`), 프론트 게이트(`npm run lint`, `npm run build`), T-FIN 전수 구조 점검(위반 0건) 및 독립 리뷰 PASS를 달성한다.

## 시험 계획

- 단위 시험: 프롬프트 조립·예산·외부 로더 폴백, OpenAI `tool_calls`/`tool_call_id` 직렬화, `jsonschema` 거부/통과, 승인 `resource` 명령/경로 매칭, `edit_file` 다중/완화/mtime/diff, `delete_file`/`move_file`, `grep`/`glob` 옵션, `ToolRepeatMonitor` 턴 수명, CUSUM 반복 감지기, 훅 5종·재귀 방지.
- 통합 시험: 모의 서버 대상 `ModelConfig` 전 필드 전달·`snap run model_id`·`/settings` `config_dir` 런타임 반영·사이드 채팅 비동기화·`ask_user` SSE 대기/회신·LSP 세션 캐시/종료·체크포인트 세션 격리 및 그림자 git 선택 복원.
- 양쪽 OS 검증: Windows + WSL(`wsl -d Ubuntu -- bash -lc`) 게이트 4종 + 프론트 lint/build.

## 문서 영향 (연쇄 반영 목록)

- `docs/DECISIONS.md` (결정 113~116 반영 완료)
- `docs/RESEARCH.md` (2027-01-02 착수 조사 반영 완료)
- `docs/plans/06-ui/parity-checklist.md` (완료 시 `P-CORE-01`~`10`, `P-UI-13` 상태 `완료` 갱신)
- `docs/plans/06-ui.md` · `docs/PLAN.md` (완료 시 07 상태 갱신)

## 리스크

- **`jsonschema` 전이 의존 라이선스**: `default-features = false`라도 전이 의존이 D4 allow 목록 밖이면 `cargo deny check`가 실패함 → T4 시작 직후 `cargo deny check`로 먼저 확인하고 위반 시 즉시 멈춤.
- **LSP 외부 바이너리 부재 환경**: 테스트·사용자 환경에 언어별 LSP 서버가 없을 수 있음 → 모의 LSP 프로세스로 단위/통합 테스트 검증하고, 실런타임은 미설치 시 무음 건너뜀(D113).
- **100줄 트리거**: 기존 파일(`body.rs`, `routes_settings.rs`, `edit/`, `grep.rs` 등)에 기능을 얹으면 100줄을 쉽게 넘음 → 구현 시점부터 책임별 하위 파일로 분리해 T-FIN 위반 0건 유지.

## DoD

- AC 1~7 전부 충족.
- Windows·WSL Rust 게이트 4종 + 프론트 게이트 통과.
- `parity-checklist.md`의 07 배정 항목(`P-CORE-01`~`10`, `P-UI-13`) 전부 `완료` 갱신.
- T-FIN 전수 구조 점검 위반 0건 및 독립 리뷰 PASS.
