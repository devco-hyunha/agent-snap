# 07-core-runtime-wiring 상세 명세

- 상위 문서: [plan.md](plan.md) · 작업 목록: [tasks.md](tasks.md) · 대조표: [../parity-checklist.md](../parity-checklist.md)
- 관련 결정: D25, D28, D31, D55, D57, D64, D68, D84, D104, D111, D113, D114, D115, D116

## 1. 런타임 프롬프트 · 외부 로더 · `AGENTS.md` 계층 (T1)

### 1.1 시스템 프롬프트 조립 계약
- 기존 1문장 스모크 `SYSTEM_NORMS`를 폐기하고 **모드별 기본 프롬프트**를 둔다.
  - **Build 모드**: 탐색→계획→최소 수정→검증 원칙, 도구 사용 규칙(읽기 전 수정 금지, 경로 경계·비밀 파일 준수, 실패 시 원인 분석 후 재시도), 간결한 보고 원칙.
  - **Plan 모드**: 읽기 전용 탐색·설계·질의 전용 원칙, 쓰기/명령 도구 차단 안내.
- **런타임 환경 주입**: 현재 OS(`std::env::consts::OS`), 아키텍처, 작업 폴더 절대 경로를 시스템 프롬프트 메타 블록에 삽입한다.
- **바이트 예산 & 첫 턴 동결**:
  - 항목별 상한(기본 규범·환경·외부 규칙·`AGENTS.md` 각 상수 정의 `consts/agent.rs`)과 전체 시스템 프롬프트 상한을 둔다. 초과 시 끝부분을 안전 UTF-8 경계에서 자르고 잘림 표기를 남긴다.
  - 세션 첫 턴에 조립한 시스템 프롬프트 스냅샷을 세션 런타임에 동결해 동일 세션 내 KV 캐시/프롬프트 일관성을 유지한다(모드 전환 시에만 재조립).

### 1.2 `prompts/` · `rules/` 외부 설정 파일 로더 (결정 116)
- 탐색 순서: (1) `<project_dir>/.snap/prompts/<name>.md` (또는 `rules/<name>.md`) → (2) `<config_dir>/prompts/<name>.md` (또는 `rules/<name>.md`) → (3) 내장 기본값 폴백.
- 파일이 없거나 공백뿐이면 오류를 내지 않고 다음 우선순위로 폴백한다. 읽기 실패(권한 오류 등) 시 경고 기록 후 폴백한다.
- 대상 파일 키(상수화): `system_build.md`, `system_plan.md`, `tool_guidance.md`, `monitor_rules.md`.

### 1.3 `AGENTS.md` 조상 방향 계층 배선
- `run/request.rs`가 단일 루트 `read_project_rules`만 부르는 배선을 `agent/project/hierarchy.rs`의 조상 방향 계층 합본 조립으로 교체한다.
- 상위→하위 우선순위 합본 결과가 `PROJECT_RULES_MAX_BYTES`를 넘으면 기존 잘림 정책(`PROJECT_RULES_OVER_LIMIT`)을 유지한다.

## 2. 프로토콜 · 모델 설정 · `/settings` · 사이드 채팅 (T2)

### 2.1 OpenAI `tool_calls` · `tool_call_id` 정식 직렬화 (`P-CORE-01`)
- `ChatMessage`에 선택 필드 추가:
  - `tool_calls: Option<Vec<ChatToolCall>>` (`id`, `r#type: "function"`, `function: { name, arguments }`)
  - `tool_call_id: Option<String>` (`role == "tool"` 메시지에 직렬화)
- `llm/client/body.rs`의 `message_value`에서 `tool_calls`·`tool_call_id`가 `Some`일 때만 해당 키를 직렬화한다. 기존 단순 텍스트/이미지 메시지의 직렬화 결과는 불변이다.
- 에이전트 루프(`agent/round.rs` 등)가 OpenAI 1안 왕복 시 assistant 메시지에 `tool_calls`를, 도구 결과 메시지에 `role: "tool"` + `tool_call_id`를 채워 넣는다.

### 2.2 모델 설정 전 필드 실전달 (`P-CORE-02`) 및 `snap run model_id` (`P-CORE-03`)
- `ModelConfig`의 `tool_call_form`(`openai`/`text`/`auto`), `sampling`, `max_tool_rounds`, `reasoning`, `extra`가 `LoopRequest`와 `ChatRequest`에 빠짐없이 전달되도록 `run/`·`server/session/turn_run*`·`agent/chat_request.rs`를 정비한다.
- `run/once.rs`에서 `request.model_id`에 실제 선택된 모델 ID를 대입한다(빈 문자열 버그 제거).

### 2.3 `/settings` 경로 정합화 & 런타임 반영 (D104)
- `server/session/routes_settings.rs`의 `project_dir.join("snap.jsonc")` 오배선을 `config::snap_file_in(config_dir)` 정본 경로로 교체한다.
- `POST /settings` 저장 성공 시 실행 중 서버 상태(`ServerState`의 런타임 설정 스냅샷: `queue_depth`, `language`, 도구 그룹 토글, 감시 모드 등)를 즉시 갱신해 재시작 없이 다음 턴부터 적용되게 한다.

### 2.4 사이드 채팅 비동기화 & 모델 반영
- `server/side/run.rs`의 동기 `prepare()` 호출을 `prepare_async()`로 교체하고, 요청에 지정된 `model`을 `SessionMaterials.model`에 전달한다. `sampling`/`reasoning`/`extra`도 선택 모델 설정을 반영한다.

## 3. 멀티모달 읽기 · `ask_user` · 도구 토글 · `execute` 개방 (T3)

### 3.1 `read_file` 매직 시그니처 이미지 판별 (D84)
- `tools/read.rs`에서 파일 앞 16바이트 매직 시그니처로 `png`(`\x89PNG\r\n\x1a\n`), `jpeg`(`\xFF\xD8\xFF`), `gif`(`GIF87a`/`GIF89a`), `webp`(`RIFF....WEBP`)를 판별한다.
- 크기 상한은 `consts/tools.rs`의 `READ_IMAGE_MAX_BYTES` (`5 * 1024 * 1024`, 5MiB).
  - 5MiB 이하: base64 data URL 멀티모달 이미지 콘텐츠 블록을 `ToolOutcome`에 첨부해 모델 요청으로 전달한다.
  - 5MiB 초과: 이미지 미첨부 + 크기 초과 안내 텍스트 반환.
- 그 외 비-UTF-8 바이너리는 기존처럼 오류 반환한다.

### 3.2 `ask_user` 대화형 질의/응답 연결 (`P-UI-13`)
- `tools/ask_user/tool.rs`의 에코 스텁(`success(question)`)을 제거한다.
- 대화형 서버/CLI 경로에서 `ApprovalRequest`의 `kind = "question"` 경로(결정 77·105·111)로 질문·선택지를 발행하고, 사용자 회신(`note` 또는 선택 답변)을 대기해 도구 결과로 반환한다.
- 비대화형 단발 실행(`snap run`)에서는 기존처럼 배치 대기 목록 기록 후 안내 반환을 유지한다.

### 3.3 선택 도구 그룹 토글 (`P-UI-13`) & `execute` 5종 개방 (D115)
- 설정 키(예: `tools.enable_symbol`, `tools.enable_web`, `tools.enable_execute`)를 `Config`·`/settings` API·UI 설정 화면 토글에 노출하고, 비활성화된 그룹의 도구는 레지스트리 노출에서 제외한다.
- `tools/execute/allowlist.rs`의 `ALLOWED_TOOL_NAMES`에 `write_file`, `edit_file`, `delete_file`, `move_file`, `run_command`를 추가한다(읽기 4종 포함 총 9종). `tool.executes_writes()`가 `true`인 모든 호출은 기존 `bridge::approved_call` 승인 게이트를 반드시 거친다.

## 4. 도구 견고성 · 스키마 검증 · 승인 매칭 (T4)

### 4.1 `run_command` 실패 출력 상한 (`P-CORE-04`)
- 비정상 종료(exit code != 0) 시에도 성공 출력과 동일하게 8,192자(D28) 상한 절단 및 잘림 안내를 적용한다.

### 4.2 `jsonschema` 일괄 검증 (D114, `P-CORE-05`)
- `crates/snap-core/Cargo.toml`에 `jsonschema = { version = "...", default-features = false }`를 추가한다.
- `tools/validate/` 모듈을 신설해 `Tool::schema()`를 컴파일·검증하는 공용 함수를 두고, 내장 도구·MCP 도구 실행 경계(`agent/tool/run.rs` 등)에서 실행 전 인자를 검증한다.
- 검증 실패 시 어떤 경로/필드가 왜 틀렸는지 짧은 한 줄 오류(`ToolOutcome::failure`)를 모델에 돌려 재시도하게 한다. 기존 `agent/text/schema.rs`도 동일 검증기를 재사용한다.

### 4.3 승인 규칙 `resource` 명령·경로 매칭 (`P-CORE-07`)
- `tools/approval/match_rules.rs`에서 `resource` 패턴이 도구 이름뿐 아니라 `run_command`의 명령 문자열(예: `cargo test*`)과 파일 도구의 대상 경로(예: `src/**`)까지 글롭/접두 매칭하도록 확장한다.
- 판정 순서 `Deny > Ask > Allow` 및 비밀 조각 영속 금지(D30·D111)는 불변이다.

### 4.4 파일·검색 도구 견고성 (`P-CORE-08·09`)
- **`edit_file`**:
  - 다중 편집 배열(`edits: [{ target, replacement }]`, 원자적 적용 — 하나라도 실패하면 전체 미적용), `replace_all: bool` 지원.
  - 정확 매칭 실패 시 줄 끝 공백·들여쓰기 차이만 완화한 1회 유일 매칭 폴백(모호하면 거부).
  - Read-before-edit(세션 내 `read_file` 기록 및 파일 `mtime` 변경 시 충돌 경고/거부).
  - 편집 성공 시 통합 diff 요약을 `ToolNoticeDetail.diff`에 채워 UI 도구 카드에 표시.
- **`delete_file` · `move_file`**:
  - `Tool` 트레이트 구현 각 1파일(`tools/delete.rs`, `tools/move_file.rs`).
  - `executes_writes() == true`, 작업 폴더 경계·`.git` 차단(D37)·비밀 파일 차단(03-3)·승인 게이트·체크포인트 연동 필수.
- **`grep` · `glob`**:
  - `grep`: `case_insensitive` (`-i`), `include_glob`, `context_lines` (`-C`), `files_only` (파일명만 출력) 인자 추가.
  - `glob`: 결과를 파일 `mtime` 최신순으로 정렬.

## 5. LSP 세션 캐시·자동 진단 · MCP 확장 · 체크포인트 (T5)

### 5.1 LSP 세션 단위 재사용 & 편집 후 자동 진단 (D57·D113, `P-CORE-10`)
- 세션별 `LspSessionPool`을 두고 언어별 LSP 프로세스를 1회 기동해 재사용한다. 세션 종료(또는 서버 종료) 시 `shutdown`/`exit`를 보내고 프로세스를 정리한다.
- `write_file`·`edit_file` 성공 직후 해당 파일 언어의 LSP가 설치돼 있으면 최대 3초(`consts/symbol.rs`) 타임아웃으로 `textDocument/didChange` 또는 `didOpen` 기반 진단을 수집해 `Error` 수준 진단만 결과 끝에 짧게 첨부한다. LSP 미설치·타임아웃 시 무음 건너뜀.

### 5.2 MCP `args`·`env`·`headers` & 공유 `export`/프로젝트 로드 (D64, `P-CORE-06`)
- `tools/mcp/decl.rs`·`decl_parse.rs`·`session_bridge/connect.rs`에 `stdio`용 `args: Vec<String>`, `env: HashMap<String, String>`(환경 변수 참조 또는 비비밀 값), 원격 HTTP용 `headers: HashMap<String, String>`(비밀 헤더 값은 자격 파일 참조로 해석) 지원을 추가한다.
- 프로젝트 선언 파일(`.snap/mcp.jsonc`) 읽기 병합 및 공유 가능한 서버 선언만 비밀 값 제외하고 내보내는 `export` 함수를 구현한다.

### 5.3 체크포인트 격리 & 그림자 git 선택 복원 (D31·D111, `P-UI-13`)
- 전역 `DEFAULT_CHECKPOINTS` static을 제거하고 세션/워크스페이스별 인스턴스 상태로 격리한다.
- 그림자 git 커밋 로그(`git log` 포맷)를 기준으로 체크포인트 목록(`id`, `turn`, `timestamp`, `summary`)을 조회하고, 지정한 커밋 해시로 선택 턴 복원(3모드: 코드만·대화만·둘 다)을 수행한다.

## 6. 감시 · 교정 · 훅 실배선 (T6)

### 6.1 감시·교정 루프 실배선 버그 수정 (05)
- `ToolRepeatMonitor` 인스턴스를 라운드마다 재생성하지 않고 **턴 전체 수명** 동안 유지한다.
- `detect-only` 모드에서도 도구 반복 감지 결과를 이벤트 싱크/SSE로 발행한다.
- 교정 루프 결과(`Applied` vs `LimitExceeded`)를 `LiveEvent` SSE 페이로드에서 명시적으로 구분해 전달한다.
- 감시 모드(`off` / `detect_only` / `correct`)를 `/settings` API와 UI 설정 화면 토글에 노출한다.

### 6.2 작성 문서 자동 감시·교정 배선 (05 AC 6)
- `write_file`·`edit_file`이 작성·수정한 텍스트 본문도 언어 혼동·반복 감시기에 통과시키고, 위반 감지 시 교정 루프/안내를 연결한다.

### 6.3 반복 교정 전략 보완 (05 논문군)
- 사문 `repetition_penalty`를 `ChatRequest`/`body.rs`에 실배선하고, 서버 지원 시 `frequency_penalty`·`presence_penalty`·`logit_bias`·DRY 파라미터를 샘플링/교정 전략에서 전달할 수 있게 한다.
- 사고(reasoning) 토큰 예산 상한 감지 및 CUSUM 기반 누적 반복 감지기를 보완한다.

### 6.4 훅 재귀 방지 & 이벤트 5종 완성 (D55)
- `retry_chain_active` 플래그를 훅 입력 컨텍스트에 실배선해 교정/재시도 사슬 중 무한 재귀 실행을 차단한다.
- 누락된 `Stop`, `SessionStart`, `SessionEnd` 훅 이벤트를 세션 시작·턴 종료·세션 종료 지점에 연결해 이벤트 5종(`SessionStart`, `UserPromptSubmit`, `PreToolUse`, `PostToolUse`, `Stop`, 추가 종료 정리 `SessionEnd`)을 완성한다.
