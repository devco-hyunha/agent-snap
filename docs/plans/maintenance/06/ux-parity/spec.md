# ux-parity 상세 명세 (Spec)

- 상위 계획: [plan.md](plan.md) · 결정: 121~124 · 대조표: `P-UI-01`~`P-UI-12`

## 1. 입력창 · 다종 컨텍스트 · `/` 슬래시 · 단축키 (`T1`)

### 1.1 다종 `@` 컨텍스트 8종 (`P-UI-01`)
- 지원 종류: `file`(기존 `context_files` 또는 `@file:L1-L20` 구간 발췌), `folder`, `diff`, `symbol`, `terminal`, `rules`, `url`, `session` (백엔드 `ContextItem` 7종 + 파일 경로 1종 = 8종).
- 중간 커서 인식: 입력창 `selectionStart` 기준으로 커서 직전 `@...` 토큰을 추출해 팝업을 열고, 선택 시 해당 토큰만 치환하며 컨텍스트 칩 목록에 추가한다.
- 전송 계약: 파일 경로는 기존 `context_files`, 나머지 7종은 `TurnRequestBody.context_items`(`type`: `folder`·`diff`·`symbol`·`terminal`·`url`·`rules`·`session`)로 전송한다.

### 1.2 `/` 슬래시 명령 (`P-UI-02`)
- 내장 명령 목록에 `/models`를 복구하고, 아래 확장 명령과 기존 창구를 연결한다:
  - `/new` → `POST /sessions`(`SESSION_CREATE_ROUTE_PATH`, 결정 103)
  - `/undo` → `POST /sessions/{session_id}/checkpoint/restore`(`CHECKPOINT_RESTORE_ROUTE_PATH`, 결정 111·124)
  - `/diff` → 우측 변경(Diff) 탭 활성화 및 `GET /diff`(`DIFF_ROUTE_PATH`) 갱신
  - `/export` → 현재 세션 대화 Markdown/JSON 클라이언트 다운로드
- 프로젝트 커스텀 슬래시 명령: `GET /commands`(상수 `COMMANDS_LIST_ROUTE_PATH`) 라우트를 신설해 결정 116 탐색 우선순위(**프로젝트 `.snap/commands/*.md` → 사용자 `config_dir/commands/*.md` → 내장 기본 명령 폴백**)로 파일명·첫 줄 설명·본문을 반환하고 `/` 팝업에 통합 표시한다(동일 이름은 상위 우선순위가 덮어씀).

### 1.3 입력 히스토리 · 드롭/붙여넣기 · 선택 첨부 · 단축키 (`P-UI-03`~`P-UI-04`)
- 입력 히스토리: 전송한 사용자 프롬프트를 세션/로컬 메모리에 최대 50건 저장하고, 입력창 첫 줄/마지막 줄에서 `↑`/`↓`로 탐색한다(한글 IME 조합 중에는 무시).
- 드롭·붙여넣기: 이미지 외 일반 텍스트/코드 파일 드롭 시 경로 또는 코드 스니펫 칩으로 첨부하고, 긴 코드 붙여넣기(예: 15줄 이상)는 코드 스니펫 첨부 옵션을 제공한다.
- 선택 영역 첨부: 파일 탭(CodeMirror 6 `lineAt`)·터미널 탭 선택 텍스트를 `@file:L1-L20` 또는 `@terminal` 칩으로 입력창에 즉시 추가한다.
- 전역 단축키: `Ctrl+N`(새 세션), `Ctrl+,`(설정), `Esc`(실행 중 턴 중단), `Ctrl+1~5`(우측 5탭 전환)를 단축키 엔진에 등록하고, 단축키 안내 모달(`Ctrl+/` 또는 설정 내 단축키 탭)을 제공한다.
- 입력 요소 판별 선행 보강(T1 소유): `ui/src/components/shortcuts/engine/check-is-input.ts`에 `target.isContentEditable` 판별을 T1에서 먼저 추가해, 새 전역 단축키와 T3 CodeMirror 6 편집기 간 키 충돌을 사전 차단한다.

## 2. 대화 · 실제 되감기 · 배너 · 승인 패턴 · 체크포인트 Diff (`T2`)

### 2.1 코드블록 · 도구 카드 · Thinking (`P-UI-05`)
- 코드블록 헤더에 `복사` 외 `파일 적용`(파일 경로 지정 후 `POST /files/write` 호출, 확인 모달 경유)과 `터미널 실행`(열린 터미널 PTY로 명령 전송 전 확인) 버튼을 추가한다.
- 도구 카드: 출력이 12줄 초과이면 기본 접기+`더 보기` 토글, JSON 인자는 키-값 구조화 표시, 파일 경로 인자 클릭 시 우측 파일 탭으로 이동한다.
- Thinking 블록: 스트리밍 중 진행 표시 + 실시간 경과 시간을 표시하고, 본문 출력이 시작되거나 턴이 끝나면 자동으로 접는다.

### 2.2 실제 턴 되감기 편집·재생성 (`P-UI-06`, 결정 124)
- 기존 체크포인트 라우트 상수(`crates/snap-core/src/consts/server.rs`) 정본을 그대로 따른다:
  - 타임라인 목록: `CHECKPOINT_LIST_ROUTE_PATH` (`GET /sessions/{id}/checkpoints`)
  - 체크포인트 복원: `CHECKPOINT_RESTORE_ROUTE_PATH` (`POST /sessions/{session_id}/checkpoint/restore`)
  - 턴별 Diff 미리보기(신규): `CHECKPOINT_DIFF_ROUTE_PATH` (`GET /sessions/{id}/checkpoints/{index}/diff`)
- `CHECKPOINT_RESTORE_ROUTE_PATH` 요청 본문에 선택적 `turn_index: Option<usize>`(1-based)를 확장해 지정 턴까지 세션을 원자 되감기한다(생략 시 기존 마지막 턴 제거 호환 유지).
- UI에서 사용자 메시지 `편집` 또는 어시스턴트 `재생성` 클릭 시 확인 창을 띄우며, 기본값은 `restore_conversation: true, restore_code: false`이고 `코드도 함께 되돌리기` 체크박스를 제공한다. 확인 시 되감기 후 수정/원본 프롬프트로 즉시 새 턴을 전송한다.

### 2.3 오류/SSE 배너 · 대화 내보내기 (`P-UI-06`)
- SSE 연결 끊김/재연결 중/복구 실패 시 대화 상단에 재연결 상태 배너(수동 재연결 버튼 포함)를 표시한다.
- 턴 실패·API 오류 시 오류 코드·메시지·재시도 버튼을 담은 상세 배너를 표시한다.
- 대화 내보내기: 현재 세션 메시지를 Markdown(`.md`) 또는 JSON(`.json`) 파일로 다운로드(Blob URL)한다.

### 2.4 승인 패턴 관리 · 체크포인트 Diff 미리보기 (`P-UI-07`, 결정 30 정합)
- 승인 패턴 저장 정본: `crates/snap-core/src/server/approval/pattern_store.rs`를 단일 정본으로 유지하되, 결정 30("규칙 파일은 사용자 설정 폴더에 두고 git 추적을 피하며 파일 도구 차단 목록에 넣는다")에 맞춰 저장 경로를 **사용자 설정 폴더(`config_dir`) 아래 프로젝트별 파일**로 통일한다(기존 `.snap/approval-patterns.json`은 읽기 호환 폴백만 유지).
- 차단·검증·동시성: `crates/snap-core/src/consts/guard.rs`의 `BLOCKED_FILE_NAMES`에 `APPROVAL_PATTERNS_FILE_NAME`을 추가해 파일 도구 접근을 차단하고, 조회·삭제(`GET /approval/patterns`, `DELETE /approval/patterns/{index}`, 상수 `APPROVAL_PATTERNS_ROUTE_PATH`·`APPROVAL_PATTERN_ITEM_ROUTE_PATH`)는 모두 `pattern_store.rs`의 `Mutex` 잠금·`is_safe_approval_pattern` 비밀 조각 재검증·`write_text_atomic` 원자 저장 및 메모리 승인 보드 동기화를 거친다.
- `CHECKPOINT_DIFF_ROUTE_PATH`(`GET /sessions/{id}/checkpoints/{index}/diff`): 그림자 Git 커밋과 현재 작업 트리 간 unified diff를 반환해 체크포인트 복원 전 미리보기 모달에 표시한다.

## 3. 우측 패널 실사용성 완성 (`T3`)

### 3.1 파일 탭 CodeMirror 6 편집기 · CRUD · 전역 grep (`P-UI-08`, 결정 123)
- 신규 npm 의존성(MIT): `@codemirror/state`, `@codemirror/view`, `@codemirror/commands`, `@codemirror/language`, `@codemirror/search`, `@codemirror/theme-one-dark`(또는 프로젝트 CSS 변수 테마) + 주요 언어 패키지(`@codemirror/lang-rust`, `javascript`, `json`, `markdown`, `html`, `css`, `python` 등 동적 `import()`).
- 마운트: `TerminalView`와 동일하게 2-인자 `createEffect(() => {}, () => { ... onCleanup(() => view.destroy()); })`로 바닐라 `EditorView`를 마운트한다.
- 안전 장치 및 계층 배치:
  - 도메인 로직(쓰기·CRUD·전역 검색)은 기존 파일 모듈 정본인 `crates/snap-core/src/server/files/`에 두고, Axum 핸들러 배선만 `crates/snap-core/src/server/listener/routes/files_ops.rs`에 얇게 둔다.
  - 모든 파일 경로 검증은 라우터 계층 정본인 `server::files::guard::resolve_project_path`(`crates/snap-core/src/server/files/guard.rs`)를 사용한다(비밀 파일·`.git`·프로젝트 경계 이탈 차단).
  - `check-is-input.ts`의 `isContentEditable` 판별은 T1에서 선행 보강하므로 T3에서는 재수정하지 않고 CodeMirror `Mod-s` 키맵만 바인딩한다.
  - `truncated === true`인 파일은 `EditorState.readOnly.of(true)`로 잠그고 안내 배너를 표시한다.
  - 서버 `POST /files/write`는 `expected_mtime_ms`를 검증해 외부 변경 충돌 시 `409 Conflict`를 반환한다.
- 파일 CRUD API: `POST /files/create`(파일/폴더 생성), `POST /files/rename`, `DELETE /files`(모두 `resolve_project_path` 차단 적용, 삭제는 UI 확인 창 필수).
- 전역 grep API: `GET /files/search?q=...&case_sensitive=...&glob=...` — 작업 폴더 내 텍스트 검색(바이너리·`.git`·비밀 파일 제외, 결과 상한 적용) 후 파일·줄 번호 클릭 시 편집기 해당 줄로 이동한다.

### 3.2 변경(Diff) 탭 Git 조작 (`P-UI-09`, 결정 122)
- 신규 서버 라우트(모두 Bearer 인증 + `workspace_root` 경계 검증 + `Command::new("git").args([...])` 인자 배열 실행):
  - `POST /diff/stage` (`{ path }`)
  - `POST /diff/unstage` (`{ path }`)
  - `POST /diff/revert-hunk` (`{ path, patch }`: `git apply --reverse --whitespace=nowarn -`)
  - `POST /diff/commit` (`{ message }`: 빈 메시지 거부, `--amend`/`--force`/원격 `push` 미지원)
- UI: 파일별 스테이지/언스테이지 토글, Hunk 헤더별 되돌리기 버튼(확인 후 실행), 상단 커밋 메시지 입력창 + 커밋 버튼.

### 3.3 터미널 · 사이드 채팅 (`P-UI-10`)
- 터미널 탭: 선택 텍스트 또는 최근 출력 스냅샷을 `@terminal` 컨텍스트 칩으로 메인 입력창에 첨부하는 버튼 추가.
- 사이드 채팅 탭: 기존 `MarkdownContent` 컴포넌트(`ui/src/components/chat/markdown-content.tsx`, 내부 `splitMarkdownBlocks` 사용)를 직접 재사용해 마크다운 렌더링을 적용하고, 응답 스트리밍 표시 및 `메인 대화로 승격`(현재 사이드 Q&A를 메인 입력창 또는 메인 턴으로 전달) 버튼을 추가한다.

## 4. 세션 검색 · 설정 UI 완성 (`T4`)

### 4.1 세션 검색·필터 (`P-UI-11`)
- 좌측 세션 목록 상단에 실시간 검색 입력(제목·ID 매칭)과 상태 필터 칩(전체 / 고정 / 실행 중 / 승인 대기 / 아카이브)을 추가한다.

### 4.2 설정 모달 완성 (`P-UI-12`, 결정 121)
- 설정 모달을 탭 구조로 확장: `일반`(큐 깊이·테마·글꼴·언어 표시) / `모델·엔드포인트` / `API 키` / `규칙` / `승인 패턴` / `단축키`.
- 신규 백엔드 API(모두 기존 `config::save` CST 원자 저장 및 비밀 보호 정본 재사용):
  - `GET /settings/config`: 엔드포인트 목록(이름·종류·주소·`has_key: bool`·`key_masked: Option<String>`) + 모델 목록 반환(**키 원문 절대 미포함**).
  - `POST/PUT/DELETE /settings/endpoints`, `POST/PUT/DELETE /settings/models`: `snap.jsonc` CST 원자 편집.
  - `PUT /settings/keys/{endpoint}` / `DELETE /settings/keys/{endpoint}`: `credentials.jsonc` 원자 편집(결정 36·39).
  - `GET /settings/rules` / `POST /settings/rules`: 프로젝트 `AGENTS.md` 및 `.snap/rules/*.md` 목록 조회·편집 저장(`server::files::guard::resolve_project_path` 경계 검증 적용).
