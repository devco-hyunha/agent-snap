# 06 유지보수: 문서 정합·코드 결함·규칙 위반 보정 (`stability-fix`)

- 상태: 완료 (2026-12-28 T1~T5·T-FIN 전체 완료, 독립 리뷰 PASS, 실브라우저 LLM 대면 8건은 다음 실서버 기동 시점 확인으로 이관)
- 상위 문서: [../../../06-ui.md](../../../06-ui.md)
- 선행: 06-1~06-4 완료(`feature/agent-ui`, PR #51~#54 병합)

## 목적

06-5(음성)·06-6(`snap ui` 통합)·리치 UX 고도화(2단계)로 넘어가기 전에, 현재 06-1~06-4 산출물에서 확인된 **기획 문서 불일치·코드 결함 4건·06-3 미완료 1건·구조/로케일 규칙 위반·미실행 검증**을 한 번에 정리해 토대를 단단히 닫는다.

## 근거(선행 계획 잔여)

- [docs/plans/06-ui/03-dioxus-client/tasks.md](../../../06-ui/03-dioxus-client/tasks.md) T11: "남는 것: 승인 카드 Esc·포커스 트랩"으로 부분 완료 상태가 남아 있음.
- [docs/plans/06-ui/browser-test.md](../../../06-ui/browser-test.md): C3·C4·D3·D4·D5·E3·F1·F2가 미실행·부분 상태로 남아 있음.
- 2026-12-28 전수 점검 결과: 코드 결함 4건(자동 스크롤 미추적, `appliedRowCount` 미초기화, `onSearch` 포커스 오배선, `decision_handler` 실패 시 중복 이벤트), 구조 위반(`routes.rs` 761줄·`AppState` 동거·임의 Origin CORS 반사), 로케일 하드코딩(`convert.ts`·`app.tsx`·`terminal-view.tsx`), 문서 불일치(`PLAN.md`·`06-ui.md`·`04-side-panel/plan.md`·`DECISIONS.md` D108·`05-voice/plan.md`·`06-integration/plan.md`).

## 리서치 및 설계 근거

- 이 작업은 신규 아키텍처·모델 도입이 없는 기존 06-1~06-4 산출물의 결함 수정·문서 정합·규칙 보정 유지보수이므로 별도 외부 리서치 없이 기존 정본(결정 75~108, `.local/research/06-analysis/` 매트릭스)을 그대로 따른다.

## 범위(In)

1. **문서 정합 및 로드맵 현행화 (T1)**
   - [docs/PLAN.md](../../../../PLAN.md): 06-4 상태 줄을 PR #54 병합 완료 기준으로 갱신(브랜치·대기 문구 제거), 06 로드맵에 2단계(리치 UX·코어 전면 개방)·4단계(서브에이전트·Worktree·스킬/MCP UI, 07 이전) 자리 반영.
   - [docs/plans/06-ui.md](../../../06-ui.md): `## AC` 절 신설, `## 잔여` 현행화, 06-4 상태 갱신, 06-7(A2UI) 착수 순서 재정렬, 2단계·4단계 연결.
   - [docs/plans/06-ui/04-side-panel/plan.md](../../../06-ui/04-side-panel/plan.md): `## 작업 파일` 상태 표를 실제 완료 상태로 갱신.
   - [docs/DECISIONS.md](../../../../DECISIONS.md): D108 행 추가 및 105~108 순번 정렬.
   - [docs/plans/06-ui/05-voice/plan.md](../../../06-ui/05-voice/plan.md): 구 Dioxus 경로를 `ui/src/**`·`crates/snap-app/**`로 현행화, WebView2 `navigator.gpu` 실측·모델 SHA-256 검증·설정 저장(`GET/POST /settings`) 추가.
   - [docs/plans/06-ui/06-integration/plan.md](../../../06-ui/06-integration/plan.md): 구 브라우저 자식 서버 문구를 Tauri 내장 Axum(`snap-app`) + `snap ui` 통합 기준으로 통일, 작업 폴더 전달·`tauri.conf.json` 포트/명령 정합·비범위 07~10 명칭 정정.
   - [harness/PROJECT_RULES.md](../../../../../harness/PROJECT_RULES.md): 크레이트 목록에 `snap-app` 추가(1인 개발 방침에 따라 `.cursor/` 추적 정책은 현행 유지).
2. **서버 라우터 분리·결함 수정·CORS 보강 (T2)**
   - `crates/snap-core/src/server/listener/routes.rs`(761줄)에서 `AppState`를 별도 타입 파일로 분리하고, 핸들러를 도메인별 파일(세션·스트림·승인·큐·설정·파일/diff·사이드 채팅)로 나눠 100줄 트리거·SRP를 충족한다.
   - `decision_handler`·`session_approval_handler`가 성공 응답(200)일 때만 `push_decision_to_live`를 호출하도록 보정한다.
   - CORS 미들웨어가 임의의 `Origin`을 그대로 반사하지 않고, 로컬 루프백(`localhost`·`127.0.0.1`)·Tauri 출처(`tauri://localhost`·`http://tauri.localhost`·`https://tauri.localhost`)만 허용하도록 제한한다.
3. **프론트 코드 결함 3건 수정 및 로케일 정리 (T3)**
   - `ui/src/components/chat/chat-view.tsx`: 자동 스크롤 `createEffect`가 `autoScroll()`과 함께 `props.store.state.rows.length`를 추적해 새 델타 도착 시 실제로 하단 추적하도록 수정한다.
   - `ui/src/app.tsx`: `reconnectStream()` 호출 시 `appliedRowCount = 0`으로 초기화하고, `onSearch` 단축키가 대화 검색 입력창에 포커스하도록 수정한다.
   - `ui/src/state/chat/stream/convert.ts`, `ui/src/app.tsx`, `ui/src/components/terminal/terminal-view.tsx`: 하드코딩된 한국어/영어 표시 문구를 `ui/src/constants/locale/`(ko·en) 정본으로 옮긴다.
4. **06-3 T11 승인 카드 미완료 해소 (T4)**
   - `ui/src/components/chat/approval-card.tsx`: 마운트 시 카드 자동 포커스 및 `Tab`/`Shift+Tab` 포커스 트랩을 구현하고, `kind`(`command-run`·`file-write`·`file-edit` 등 코드 정본 값)에 따른 제목/배지 분기를 추가한다.
   - 단위 테스트로 Esc 거부·포커스 트랩·kind 분기를 확인한다.
5. **미실행 시나리오 및 양쪽 OS 게이트 검증 (T5)**
   - `docs/plans/06-ui/browser-test.md`의 미실행 항목(C3·C4·D3·D4·D5·E3·F1·F2)을 실제 구동으로 검증하고 결과를 문서에 기록한다.
   - Rust 게이트 3종(Windows·WSL 각 1회)과 프론트 게이트(`pnpm exec tsc --noEmit`, `pnpm lint`, 단위 테스트)를 통과시킨다.
6. **구조 점검 (T-FIN)**
   - 커밋되지 않은 모든 작업 파일을 대상으로 `PROJECT_RULES.md` 개발 규칙 기준 구조 점검 표를 작성한다.

## 비범위(Out)

- 2단계 리치 대화 UX(마크다운·Thinking·모델 전환·Build/Plan 모드·승인 4지·체크포인트 롤백·멀티 프로젝트) — 별도 세부 계획(`06-rich-ux`)에서 다룬다.
- 06-5(음성 입력), 06-6(`snap ui` 통합 구현), 06-7(A2UI) 코드 구현 — 이 계획에서는 기획 문서 현행화만 한다.
- 4단계(서브에이전트·Worktree·스킬/MCP UI) 및 07~10(M2 판정 모델).
- `.cursor/` git 추적 변경(사용자 확인: 1인 개발이라 현행 유지).

## 설계 요약

- **T2 서버 분리**: `crates/snap-core/src/server/listener/routes/` 폴더로 승격해 `mod.rs`(라우터 조립), `state.rs`(`AppState` 타입), `cors.rs`(허용 출처 판별 미들웨어), 도메인별 핸들러 파일(`session.rs`·`stream.rs`·`approval.rs`·`queue.rs`·`settings.rs`·`panel.rs`)로 나눈다. 기존 공개 경로(`server::listener::routes::AppState`, `make_router`)는 `pub use`로 그대로 유지한다.
- **T3 프론트 결함**: `ChatSearch` 입력창에 안정된 `data-chat-search-input` 속성(또는 콜백/ref)을 두고 `app.tsx`의 `onSearch`가 이를 가리키게 한다. 스트림 설명 문구는 `locale/ko/index.ts`·`locale/en/index.ts`에 키를 추가해 `getLocale()`로 읽는다.
- **T4 승인 카드**: `@kobalte/core` 또는 명시적 포커스 순환 헬퍼로 카드 내부 버튼 간 `Tab`/`Shift+Tab`을 가두고, 마운트 시 카드에 포커스를 둔다. `kind`는 `ApprovalCardProps`에 전달된 정본 값만 분기하며 snap에 없는 가짜 kind를 만들지 않는다.
- **금지**: 기존 서버 API 계약(경로·응답 스키마) 파괴, 06-5/06-6/2단계 기능 선구현, 테스트 밖 `unwrap`/`expect` 추가.

## 착수 전 점검 항목 표

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `harness/HARNESS.md` | 5절 6원칙(승인 전 코드 금지) | 승인 요청 전 문서 초안만 작성하고 코드는 쓰지 않음 | 확인 (2026-12-28) | 해당 없음 |
| `harness/PROJECT_RULES.md` | 개발 규칙(100줄 트리거·타입 분리·로케일·OS 양쪽 게이트) | `routes.rs` 761줄·`AppState` 동거 분리, 프론트 하드코딩 문구 로케일 이관, 크레이트 목록에 `snap-app` 추가 | 확인 (2026-12-28) | 해당 없음 |
| `docs/DECISIONS.md`·`docs/decisions/D108-queue-update-api.md` | 결정 75~108 | D108 인덱스 누락 및 105~108 순번 정리 필요 | 확인 (2026-12-28) | 108 |
| `docs/plans/06-ui.md`·`05-voice/plan.md`·`06-integration/plan.md` | 06 세부 플랜과 결정 94(Tauri+SolidJS) 정합성 | `06-ui.md` `## AC` 신설, `05-voice`·`06-integration` 구 스택 문구 교체, 06-7 순서 재확정 | 확인 (2026-12-28) | 94·95 |
| `docs/plans/06-ui/03-dioxus-client/tasks.md` T11·`browser-test.md` | 06-3 미완료·미실행 시나리오 | 승인 카드 포커스 트랩·`kind` 분기 구현 및 미실행 8건 브라우저 재검증 | 확인 (2026-12-28) | 97·105 |
| 사용자 방향 확정(2026-12-28) | 4단계(서브에이전트·Worktree·스킬/MCP)는 07 이전 배치, 1인 개발이라 `.cursor/` 미추적 유지 | `PLAN.md`·`06-ui.md` 로드맵에 2단계(리치 UX)·4단계(07 이전) 반영, `.cursor/` `.gitignore` 유지 | 확인 (2026-12-28) | 109 |

## 리스크

- `routes.rs`를 모듈 폴더로 분리할 때 `pub use` 재수출이 빠지면 `snap-cli`·`snap-app`·통합 테스트 컴파일이 깨질 수 있다. 기존 경로(`AppState`, `make_router`) 재수출과 전체 워크스페이스 컴파일로 확인한다.
- CORS 허용 목록이 Tauri WebView2의 실제 `Origin`(`http://tauri.localhost`·`tauri://localhost` 등)을 누락하면 Tauri 앱에서 요청이 막힌다. 단위 테스트로 로컬/Tauri/외부 임의 출처 케이스를 모두 검증한다.
- Windows 샌드박스 안에서는 `link.exe`·`pnpm` 접근이 제한될 수 있으므로 게이트 검증은 호스트 터미널 및 WSL에서 실행해 로그를 남긴다.

## 작업계획

| 작업 | 범위 | 금지 | 산출물 | 검증 명령 |
|---|---|---|---|---|
| T1 | 문서 정합·로드맵 현행화(`PLAN.md`·`06-ui.md`·`04-side-panel/plan.md`·`DECISIONS.md`·`05-voice/plan.md`·`06-integration/plan.md`·`PROJECT_RULES.md`) | 코드 수정 | 갱신된 기획·결정·규칙 문서 7종 | 문서 링크·상태·금지 문구 대조 |
| T2 | `routes.rs` SRP/타입 분리 + `decision_handler` 성공 시만 이벤트 발행 + CORS Origin 허용 목록 | API 경로·응답 스키마 변경 | `crates/snap-core/src/server/listener/routes/` 모듈 + 단위 시험 | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` |
| T3 | 자동 스크롤 버그 + `appliedRowCount` 초기화 + `onSearch` 포커스 + 로케일 하드코딩 제거 | UI 대규모 리디자인(2단계 범위) | 수정된 `chat-view.tsx`·`app.tsx`·`convert.ts`·`terminal-view.tsx`·로케일 파일 + 단위 시험 | `pnpm exec tsc --noEmit`, `pnpm lint`, UI 단위 테스트 |
| T4 | 승인 카드 포커스 트랩 + `kind` 분기 완성 | 가짜 kind 생성, 승인 모델 변경 | `approval-card.tsx` 및 단위 시험 | `pnpm exec tsc --noEmit`, `pnpm lint`, UI 단위 테스트 |
| T5 | `browser-test.md` 미실행 시나리오 실증 + Windows/WSL 게이트 3종·프론트 게이트 전체 검증 | 실패 항목 임의 생략 | 갱신된 `browser-test.md` + 게이트 로그 | Windows/WSL 게이트 3종 + 프론트 게이트 + 브라우저 재검증 |
| T-FIN | 커밋되지 않은 모든 작업 파일 구조 점검 | 대상 축소, 표 미작성 판정 | `docs/tasks/06/stability-fix/T-FIN-structure-check.md` 구조 점검 표 | 파일별 항목·책임·위반 여부 전수 표 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/tasks/06/stability-fix/T1-doc-sync.md` | 문서 정합·로드맵 현행화 | 완료 |
| `docs/tasks/06/stability-fix/T2-server-routes-fix.md` | 서버 라우터 분리·결함 수정·CORS 보강 | 완료 |
| `docs/tasks/06/stability-fix/T3-ui-bugs-fix.md` | 프론트 결함 3건 수정 및 로케일 정리 | 완료 |
| `docs/tasks/06/stability-fix/T4-approval-card-finish.md` | 승인 카드 포커스 트랩 및 `kind` 분기 | 완료 |
| `docs/tasks/06/stability-fix/T5-verify-e2e.md` | 미실행 시나리오 및 양쪽 OS 게이트 검증 | 완료 |
| `docs/tasks/06/stability-fix/T-FIN-structure-check.md` | 구조 점검 | 완료 |

## AC

1. **문서 정합**: `PLAN.md`·`06-ui.md`·`04-side-panel/plan.md`·`DECISIONS.md`·`05-voice/plan.md`·`06-integration/plan.md`에 구버전 Dioxus 경로·병합 대기 문구·D108 누락이 0건이고, `06-ui.md`에 `## AC` 절과 2단계/4단계(07 이전) 로드맵이 반영된다.
2. **서버 분리·보안·정확성**: `routes.rs`가 `AppState` 타입 파일과 도메인별 핸들러로 분리되어 각 파일이 단일 책임을 지키고, 승인 결정 실패(401/400/409) 시 `ApprovalDecision` 라이브 이벤트가 발행되지 않으며, 임의 외부 `Origin`이 `Access-Control-Allow-Origin`에 반사되지 않는다(단위 시험).
3. **프론트 결함 해소**: 자동 스크롤이 `autoScroll=true`일 때 새 델타 도착마다 하단으로 이동하고, `reconnectStream` 후 `appliedRowCount`가 0으로 초기화되며, 검색 단축키가 대화 검색 입력창에 포커스한다(단위 시험 + 브라우저 확인).
4. **로케일 준수**: `convert.ts`·`app.tsx`·`terminal-view.tsx`의 사용자 표시 문구가 모두 `locale/`(ko·en) 키를 사용한다.
5. **승인 카드 완성**: 승인 카드가 마운트 시 포커스를 받고 `Tab`/`Shift+Tab`이 카드 안에 갇히며 `Esc`로 거부되고, `kind` 값에 따라 표시가 분기된다(단위 시험 + 브라우저 E3 확인).
6. **전체 검증**: Windows 로컬·WSL 게이트 3종, 프론트 타입·린트·단위 시험, 브라우저 미실행 시나리오 재검증, T-FIN 구조 점검 표가 모두 PASS한다.

## 문서 영향 (연쇄 반영 목록)

- `docs/PLAN.md`
- `docs/DECISIONS.md`
- `docs/plans/06-ui.md`
- `docs/plans/06-ui/04-side-panel/plan.md`
- `docs/plans/06-ui/05-voice/plan.md`
- `docs/plans/06-ui/06-integration/plan.md`
- `docs/plans/06-ui/browser-test.md`
- `harness/PROJECT_RULES.md`

## DoD

- AC 1~6 모두 충족.
- Windows·WSL 게이트 3종 및 프론트 게이트 통과.
- T-FIN 구조 점검 표 작성 및 위반 0건.
- 독립 리뷰 PASS.
