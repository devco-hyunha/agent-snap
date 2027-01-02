# ux-parity: 입력·컨텍스트·대화·우측 패널·설정 UI 동등성 마감

- 상태: 완료 (2027-01-02 T1~T4·T-FIN 완료, Windows 4종·WSL 3종·UI 게이트 통과, 독립 리뷰 r2 PASS, 결정 121~124)
- 상위 문서: [../../../06-ui.md](../../../06-ui.md) · 대조표: [../../../06-ui/parity-checklist.md](../../../06-ui/parity-checklist.md) · 상세 명세: [spec.md](spec.md) · 작업 목록: [tasks.md](tasks.md)
- 선행: `08-context-memory-engine` 완료(`TurnRequestBody.context_items` 7종 서버 주입 API 확보)

## 근거(선행 계획 잔여)

- 선행 계획 [`08-context-memory-engine`](../../../06-ui/08-context-memory-engine/plan.md) 완료(PR #59)로 코어 컨텍스트 압축·다종 `@` 서버 주입(`P-CORE-11`)·캐싱/비용 추적(`P-CORE-12`)이 닫혔다.
- [`parity-checklist.md`](../../../06-ui/parity-checklist.md) 2절에 배정된 일상 UI 공백 12종(`P-UI-01`~`P-UI-12`)을 이 유지보수 계획에서 완결한다.

## 목적

`06-ux-polish` 이후 남아 있던 **일상 코딩 에이전트 UI 공백 12종(`P-UI-01`~`P-UI-12`)**과 필요한 서버 API를 한 번에 마감해 Cursor·Claude Code·OpenCode 등과 동등한 일상 사용성을 갖춘다.

## 리서치 및 설계 근거

- **기존 18종 분석 계승 ([RESEARCH.md](../../../../RESEARCH.md))**: [`01-study-inspect`](../../../06-ui/01-study-inspect/plan.md)의 18종 화면·흐름 분석(`.local/research/06-analysis/` 매트릭스)과 `05-rich-ux`·`06-ux-polish`·`08-context-memory-engine` 계약(`ContextItem` 7종, 체크포인트 2플래그, 승인 4지, `config::save` CST 원자 저장)을 그대로 이어받는다.
- **2027-01-02 파일 탭 편집기 조사 ([RESEARCH.md](../../../../RESEARCH.md), `.local/research/2027-01-02-ux-parity-code-editor.md`)**:
  - CodeMirror 6 바닐라 직접 마운트 vs 자체 `<textarea>` 오버레이 vs Monaco vs `prism-code-editor` 비교 결과, 한글 IME 안정성·가상 스크롤·정확한 줄 범위(`@file:L1-L20`) 추출·SolidJS 2.0.6 호환(`TerminalView`의 `createEffect`/`onCleanup` 패턴)·번들 크기(~100–125 KB gzip, 언어 동적 `import()`) 균형이 가장 우수한 **CodeMirror 6 바닐라 직접 마운트**를 채택한다(결정 123).

## 범위(In)

### T1. 입력창 · 다종 컨텍스트(`+ 컨텍스트` / `@`) · `/` 슬래시 · 단축키 (`P-UI-01`~`P-UI-04`)
- `+ 컨텍스트` 팝업 및 `@` 멘션을 파일·이미지 전용에서 **파일·폴더·Diff·심볼·터미널·규칙·URL·세션** 8종으로 확장(`TurnRequestBody.context_items` 연동)하고, 입력창 중간 커서 위치 `@` 멘션 자동완성을 지원한다.
- `/` 슬래시 팝업에 `/models`를 복구하고 `/new`·`/undo`·`/diff`·`/export` 및 프로젝트 커스텀 슬래시 명령(`.snap/commands/*.md` 또는 `prompts/commands`)을 조회·연동한다.
- 입력 히스토리(`↑`/`↓`), 일반 파일·코드 스니펫 드래그·붙여넣기, 파일 뷰어/터미널 선택 영역 컨텍스트 첨부(`@file:L1-L20`), 전역 단축키 확장(`Ctrl+N`, `Ctrl+,`, `Esc` 중단, 탭 전환) 및 단축키 안내 모달을 구현한다.

### T2. 대화 · 스트림 · 승인 규칙 · 체크포인트 Diff (`P-UI-05`~`P-UI-07`)
- 코드블록 `파일 적용`·`터미널 실행` 버튼, 도구 카드 긴 결과 접기·구조화 인자 표시·파일 이동, Thinking 스트리밍 상태·소요 시간·자동 접기를 추가한다.
- 메시지 편집·재생성이 **실제 지정 턴 되감기·교체**로 동작하게 보완한다(결정 124: 대화만 되감기 기본, 코드 동시 되돌리기 체크박스 선택).
- 오류 상세 배너·SSE 끊김/재연결 상태 배너 및 대화 내보내기(Markdown/JSON)를 추가한다.
- `pattern_store.rs`(사용자 설정 폴더 기준, 결정 30) 승인 패턴 규칙의 조회·삭제 API/UI와 체크포인트 복원 전 Diff 미리보기 API/UI를 구현한다.

### T3. 우측 패널 실사용성 완성 (`P-UI-08`~`P-UI-10`)
- **파일 탭**: CodeMirror 6 바닐라 직접 마운트 인라인 편집·저장(결정 123, `mtime` 충돌 검사·`truncated` 읽기 전용 잠금·`isContentEditable` 단축키 충돌 차단·언어 동적 로드), 파일/폴더 생성·이름변경·삭제 API/UI(경계·비밀 파일 차단), 워크스페이스 전역 텍스트 검색(grep) API/UI, 파일/선택 영역 컨텍스트 추가 버튼.
- **변경(Diff) 탭**: 사용자 명시 버튼 전용 Git 스테이징(`stage`/`unstage`)·Hunk 단위 되돌리기(`revert-hunk`)·로컬 커밋(`commit`) UI/API(결정 122, `push`·`--force`·`--amend` 제외).
- **터미널·사이드 채팅 탭**: 터미널 출력 컨텍스트 첨부(`@terminal`), 사이드 채팅 마크다운 렌더링·스트리밍·메인 대화 승격.

### T4. 세션 검색 · 설정 UI 완성 (`P-UI-11`~`P-UI-12`)
- 세션 목록 실시간 검색·상태별 필터(전체/고정/실행 중/승인 대기/아카이브)를 추가한다.
- 설정 모달에 **모델·엔드포인트·API 키(결정 121: `has_key`+마스킹 조회, `credentials.jsonc` 원자 저장·원문 비노출)·규칙(`AGENTS.md`/프로젝트 규칙)·단축키** 관리 화면 및 백엔드 설정 API를 완성한다.

## 비범위(Out)

- `snap ui` 통합·Tauri 데스크톱 셸·멀티 워크스페이스·터미널 멀티탭(`09-integration/`).
- 음성 입력(`10-voice/`), A2UI(`11-a2ui/`), 서브에이전트·MCP/스킬 UI·Worktree·Take control(`12-next-gen/`).
- Git 원격 조작(`git push`·`pull`·`fetch`·`--force`·`--amend`).

## 착수 전 점검 항목 표

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `harness/HARNESS.md` · `harness/profiles/cloud.md` | 5절 승인·안전 6원칙, Tier 2 분기 | 기획·점검표 승인 전 코드 미작성, T-FIN 독립 리뷰 및 양쪽 OS 게이트 순차 실행 필수 | 확인 (2027-01-02) | 해당 없음 |
| `harness/PROJECT_RULES.md` · `.cursor/rules/code-conventions.mdc` · `quality-verification.mdc` | Rust 100줄 트리거·타입/로직 분리·`consts`/`locale`·OS 게이트 순차 실행, FE 타입 분리·화살표 함수·Tailwind 토큰·`any` 금지 | 신규 백엔드 라우트는 `routes/` 하위 100줄 이하 모듈로 분리, 프론트는 `@kobalte/core` 2.1.2 + Tailwind 유지 | 확인 (2027-01-02) | 해당 없음 |
| `docs/DECISIONS.md` (D30·D37·D94·D99·D101·D104·D107·D111·D119) | 비밀 파일/조각 차단, 단축키 엔진, D107 설정 범위(큐 깊이), D111 승인 4지·체크포인트 2플래그, D119 `@` 7종 서버 주입 | 설정 API를 모델·엔드포인트·API 키(마스킹 조회·원자 저장)·규칙으로 확장, 메시지 되감기는 대화만 기본 + 코드 체크박스 선택 | 확인 (2027-01-02) | 결정 121·124 |
| `docs/plans/06-ui/parity-checklist.md` · `.local/research/2027-01-02-ux-parity-code-editor.md` | `P-UI-01`~`P-UI-12` 전수 항목, 파일 탭 편집기 4종 리서치 비교 | CodeMirror 6 바닐라 마운트 + 언어 동적 로드 + `isContentEditable` 단축키 차단 + `truncated` `readOnly`, Git 버튼 전용 라우트(`push`/`force`/`amend` 제외) | 확인 (2027-01-02) | 결정 122·123 |

## 작업계획

| 작업 | 범위 | 금지 | 산출물 | 검증 명령 |
|---|---|---|---|---|
| T1 | `+ 컨텍스트`/`@` 8종(`context_items` 연동)·중간 커서 자동완성, `/` `/models` 복구·확장·커스텀 명령(결정 116 우선순위), 입력 히스토리·일반 파일/스니펫 드롭·붙여넣기·선택 영역 첨부(`@file:L1-L20`), 전역 단축키 확장·`check-is-input.ts` `isContentEditable` 보강·단축키 안내 모달 | 기존 파일/이미지 첨부 회귀, `any` 타입, `ui/src` 인라인 타입 정의, 하드코딩 사람 문구 | `crates/snap-core/src/server/listener/routes/commands.rs`, `crates/snap-core/src/consts/server.rs`, `crates/snap-core/src/locale/{ko,en}/`, `ui/src/constants/locale/{ko,en}/`, `ui/src/state/prompt/`, `ui/src/components/prompt/`, `ui/src/components/shortcuts/` | Rust 게이트 3종 + `ui/` `npx tsc --noEmit`·`npm run lint`·`npm run build`·`node --test` |
| T2 | 코드블록 파일 적용·터미널 실행, 도구 카드 접기·구조화 인자·파일 이동, Thinking 스트림/실시간 경과 시간/자동 접기, 실제 턴 되감기 편집·재생성(D124), 오류/SSE 재연결 배너·대화 내보내기, 승인 패턴 조회/삭제(D30 정합)·체크포인트 Diff 미리보기 API/UI | 무검증 파일 덮어쓰기, 승인 게이트 우회, 의도치 않은 코드 자동 롤백, 하드코딩 사람 문구 | `crates/snap-core/src/server/approval/pattern_store.rs`, `crates/snap-core/src/consts/{server,guard}.rs`, `crates/snap-core/src/server/listener/routes/{approval_patterns,checkpoint,checkpoint_diff}*`, `crates/snap-core/src/locale/{ko,en}/`, `ui/src/constants/locale/{ko,en}/`, `ui/src/components/chat/`, `ui/src/state/chat/` | Rust 게이트 3종 + `ui/` `npx tsc --noEmit`·`npm run lint`·`npm run build`·`node --test` |
| T3 | CodeMirror 6 바닐라 마운트 인라인 편집·저장(D123)·파일 CRUD·전역 grep API/UI(`server/files/` + 라우트), 변경 탭 Git 스테이징·Hunk 되돌리기·로컬 커밋 API/UI(D122), 터미널 출력 컨텍스트 첨부, 사이드 채팅 `MarkdownContent` 재사용·스트리밍·메인 승격 | `.env`/`.git`·경계 밖 파일 쓰기/삭제, `git push`/`--force`/`--amend`, 셸 문자열 실행, `truncated` 파일 편집 허용, `check-is-input.ts` 재수정, 하드코딩 사람 문구 | `crates/snap-core/src/server/files/`, `crates/snap-core/src/server/listener/routes/{files_ops,diff_git}*`, `crates/snap-core/src/consts/server.rs`, `crates/snap-core/src/locale/{ko,en}/`, `ui/package.json`, `ui/src/constants/locale/{ko,en}/`, `ui/src/components/{files,diff,terminal,side-chat}/` | Rust 게이트 3종 + `ui/` `npx tsc --noEmit`·`npm run lint`·`npm run build`·`node --test` |
| T4 | 세션 목록 실시간 검색·상태별 필터, 설정 모달(모델·엔드포인트·API 키 D121·규칙·승인 패턴·단축키) 및 백엔드 설정/자격/규칙 API 완성 | API 키 원문 응답·로그 노출, `snap.jsonc`에 키 기록, 비밀 조각 검증 우회, 하드코딩 사람 문구 | `crates/snap-core/src/server/listener/routes/{settings_config,settings_keys,settings_rules}*`, `crates/snap-core/src/consts/server.rs`, `crates/snap-core/src/locale/{ko,en}/`, `ui/src/constants/locale/{ko,en}/`, `ui/src/components/{session,settings}/`, `ui/src/state/{session,settings}/` | Rust 게이트 3종 + `ui/` `npx tsc --noEmit`·`npm run lint`·`npm run build`·`node --test` |
| T-FIN | Windows·WSL Rust 게이트 4종 순차 실행(`cargo deny check` 포함) + `ui/` 타입검사/lint/build/test + 전수 구조 점검 표(100줄·타입 분리·주석) + 독립 리뷰 PASS + 문서 연쇄 갱신 | Windows·WSL 동시 실행, 미측정 항목 생략, 범위 밖 파일 변경 | `docs/tasks/06/ux-parity/T-FIN-structure-check.md`, `docs/reviews/06/ux-parity-r1.md` | Windows 게이트 4종 → WSL 게이트 3종 → `ui/` `npx tsc --noEmit`·`npm run lint`·`npm run build`·`node --test` |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/tasks/06/ux-parity/T1-composer-context-slash-shortcuts.md` | T1 입력창·다종 `@`·`/`·히스토리·단축키 (`P-UI-01`~`P-UI-04`) | 완료 |
| `docs/tasks/06/ux-parity/T2-chat-rewind-banners-approval-checkpoint.md` | T2 대화·실제 턴 되감기·배너·내보내기·승인 패턴·체크포인트 Diff (`P-UI-05`~`P-UI-07`) | 완료 |
| `docs/tasks/06/ux-parity/T3-side-panel-editor-git-sidechat.md` | T3 파일 편집기(CM6)·CRUD·grep·Git 탭·터미널/사이드 채팅 (`P-UI-08`~`P-UI-10`) | 완료 |
| `docs/tasks/06/ux-parity/T4-session-search-settings-ui.md` | T4 세션 검색/필터·설정 UI 완성 (`P-UI-11`~`P-UI-12`) | 완료 |
| `docs/tasks/06/ux-parity/T-FIN-structure-check.md` | T-FIN 양쪽 OS 게이트 순차 실행·전수 구조 점검·독립 리뷰 | 완료 |

## AC (인수 조건)

1. **다종 컨텍스트·슬래시·입력 UX (`P-UI-01`~`P-UI-04`)**: Given 사용자가 입력창 중간이나 `+ 컨텍스트` 팝업에서 `@` 8종(파일·폴더·Diff·심볼·터미널·규칙·URL·세션) 또는 `/` 명령(`/models`·`/new`·`/undo`·`/diff`·`/export`·커스텀 명령)을 선택할 때, When 턴을 전송하거나 `↑`/`↓` 히스토리·단축키(`Ctrl+N`, `Ctrl+,`, `Esc` 중단, 탭 전환)를 누르면, Then `TurnRequestBody.context_items`로 정확히 전송되고 모든 입력·단축키가 충돌 없이 동작한다.
2. **대화·되감기·배너·승인/체크포인트 (`P-UI-05`~`P-UI-07`)**: Given 대화 중 코드블록·도구 카드·Thinking·체크포인트·승인 패턴이 있을 때, When 사용자가 코드 적용/실행, 턴 편집·재생성(대화만 기본+코드 선택 체크박스, D124), 대화 내보내기(MD/JSON), 승인 패턴 삭제, 체크포인트 Diff 미리보기를 수행하면, Then 지정 턴으로 실제 되감기·재실행되고 오류/SSE 끊김 배너와 미리보기가 정확히 표시된다.
3. **우측 파일 탭 편집·CRUD·grep (`P-UI-08`)**: Given 우측 파일 탭에서 파일을 열었을 때, When CodeMirror 6 편집기(D123)로 수정·저장(`Ctrl+S`)·선택 영역 `@file:L1-L20` 첨부·파일/폴더 CRUD·전역 grep을 실행하면, Then `mtime` 충돌 검사·`truncated` 읽기 전용 잠금·`isContentEditable` 단축키 보호·경계/비밀 파일 차단이 동작하며 변경이 안전하게 반영된다.
4. **우측 Diff·터미널·사이드 채팅 (`P-UI-09`~`P-UI-10`)**: Given 작업 폴더에 변경사항과 터미널·사이드 채팅이 있을 때, When 사용자가 변경 탭에서 스테이징·언스테이징·Hunk 되돌리기·로컬 커밋(D122)을 실행하고 터미널 출력 첨부 및 사이드 채팅 마크다운·스트리밍·메인 승격을 실행하면, Then `push`/`--force`/`--amend` 없이 안전하게 로컬 Git이 갱신되고 사이드 채팅·터미널 내용이 메인 대화와 연동된다.
5. **세션 검색·설정 UI (`P-UI-11`~`P-UI-12`)**: Given 여러 세션과 `snap.jsonc`·`credentials.jsonc`·`AGENTS.md`가 있을 때, When 사용자가 세션 검색/필터를 적용하고 설정 모달에서 모델·엔드포인트·API 키(D121)·규칙·단축키를 관리하면, Then 키 원문 노출 없이 `credentials.jsonc`와 설정/규칙이 원자 저장·즉시 반영된다.
6. **전체 검증·구조 정합**: Windows 게이트 4종 → WSL 게이트 3종(순차 실행), `ui/` `npx tsc --noEmit`·`npm run lint`·`npm run build`·`node --test`, T-FIN 전수 구조 점검(위반 0건) 및 독립 리뷰 PASS를 달성한다.

## 시험 계획

- **Rust 단위·통합 시험**: 커스텀 슬래시 명령 탐색, 지정 턴 되감기(대화 전용/코드 동시), 승인 패턴 조회·삭제, 체크포인트 Diff 미리보기, 파일 저장(`mtime` 충돌·비밀 파일/경계 차단)·CRUD·grep, Git 스테이징·Hunk 되돌리기·로컬 커밋(인자 검증·경계 차단), 설정/모델/엔드포인트/API 키(`has_key`+마스킹·원문 비노출)/규칙 저장·조회.
- **프론트엔드 검증**: 순수 로직 단위 시험(`node --test`: `@` 중간 커서 파서, 히스토리 탐색, 대화 MD/JSON 내보내기, 세션 검색/필터, 단축키 `isContentEditable` 경계), `npx tsc --noEmit`, `npm run lint`, `npm run build`.
- **양쪽 OS 검증**: Windows Rust 게이트 4종 완료 후 WSL(`wsl -d Ubuntu -- bash -lc`) Rust 게이트 3종 순차 실행.

## 문서 영향 (연쇄 반영 목록)

- `docs/DECISIONS.md` (결정 121~124 반영 완료)
- `docs/RESEARCH.md` (파일 탭 코드 편집기 비교 조사 반영 완료)
- `docs/plans/06-ui/parity-checklist.md` (완료 시 `P-UI-01`~`P-UI-12` 상태 `완료` 갱신)
- `docs/plans/06-ui.md` · `docs/PLAN.md` (완료 시 `ux-parity` 상태 `완료` 갱신)

## 리스크

- **CodeMirror 6과 전역 단축키 충돌**: `contentEditable` 내부에서 `Ctrl+Z`·`Ctrl+S`·`Esc` 등이 전역 단축키 엔진에 가로채일 위험 → T1에서 `check-is-input.ts`에 `isContentEditable` 판별을 선행 보강하고, T3에서 에디터 `Mod-s` 키맵 명시로 차단.
- **기존 100줄 초과 라우트/컴포넌트**: 수정하는 기존 Rust 파일이 100줄을 넘으면 오버레이 규칙에 따라 하위 책임 분리 병행, 신규 백엔드 라우트는 기능별 100줄 이하 파일로 신설.
- **Hunk 단위 되돌리기 패치 오류**: 부분 패치 문자열 조립 실수로 `git apply`가 실패할 수 있음 → 서버에서 통일된 unified diff hunk 추출 후 `git apply --reverse --whitespace=nowarn -`로 검증·적용하고 실패 시 명확한 400/409 오류 반환.
- **API 키 노출 위험**: 설정 조회 응답이나 오류 메시지에 키 원문이 섞이지 않도록 `SecretString`·`has_key: bool` 전용 DTO로 타입 수준에서 분리.

## DoD

- AC 1~6 전부 충족.
- Windows Rust 게이트 4종 → WSL Rust 게이트 3종 순차 통과, `ui/` `npx tsc --noEmit`·`npm run lint`·`npm run build`·`node --test` 통과.
- `parity-checklist.md`의 `P-UI-01`~`P-UI-12` 상태 `완료` 갱신.
- T-FIN 전수 구조 점검 위반 0건 및 독립 리뷰 PASS.
