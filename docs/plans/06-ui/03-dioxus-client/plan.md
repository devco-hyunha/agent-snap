# 06-3 클라이언트: 상세 기획

- 상태: 완료
- 상위 문서: [../../06-ui.md](../../06-ui.md)
- 선행: 06-2 서버 확장
- 브랜치: `feature/agent-ui-client`
- 스택: Tauri 2.13.1 + SolidJS 2.0.6 (결정 94). 프론트 구조·스타일·UI 정본은 결정 100(2026-12-24 사용자 결정)이고, UI 패키지는 결정 101(2026-12-24, `solid-ui` 기각 → `@kobalte/core` 2.1.2)로 정정됐다. 폴더 이름의 "dioxus-client"는 결정 93이 부여한 이름이라 그대로 둔다.
- 범위 재작성: 2026-12-24 결정 97 — 조사 log 대조로 기능 누락을 되살려 task 범위를 다시 잡았다. 대조표 정본: [feature-parity.md](../../tasks/06/03-dioxus-client/feature-parity.md). 2026-12-24 재배열: 번호=실행 순서, 미루기 없음.

## 목적

Tauri 앱으로 3분할 재현 UI를 만든다. 06-2가 확정한 SSE 스트림을 받아 대화를 그리고, 세션 생성·선택, 입력창 전송, 승인 카드, interrupt, 중간 지시 큐를 동작시키게 한다. 우측 패널은 자리에만 두고 내용은 06-4가 채운다.

## 리서치 및 설계 근거

- 스택 결정: `.local/research/2026-12-23-tauri-solidjs-stack.md`(공식 자료 열람 34건) — Tauri 코어 임베드·Axum 동시 구동·SolidJS·xterm.js·WebGPU·번들 실측. 정본: [decisions/D94-tauri-solidjs-ui-stack.md](../../../decisions/D94-tauri-solidjs-ui-stack.md).
- 프론트 구조 정본: [decisions/D100-tailwindcss-normalize.md](../../../decisions/D100-tailwindcss-normalize.md) — Tailwind CSS, normalize.css, 폴더 구조, 화살표 함수 상수·별도 타입/상수 파일 규칙. UI 패키지 정본: [decisions/D101-kobalte-ui-package.md](../../../decisions/D101-kobalte-ui-package.md) — `@kobalte/core` 2.1.2(`solid-ui` 기각).
- 범위 확장: 결정 97(`docs/decisions/D97-06-3-feature-parity.md`) — 18종 조사 log와 06-3 문서의 기능 대조 결과. 대조표는 [feature-parity.md](../../tasks/06/03-dioxus-client/feature-parity.md)가 유지한다.
- 방향 재검토: `.local/research/2026-12-23-dioxus-web-vs-tauri.md`(Dioxus 독립 방식 vs Tauri 비교).
- 선행 분석: 06-1(`docs/tasks/06/01-study-inspect/T1-study.md`, `.local/research/06-analysis/ui-survey/ui-matrix.md`) — 3분할 레이아웃·승인 카드·뷰/로직 분리·가상화 관행.
- 선행 서버: 06-2가 확정한 SSE 계약(이벤트 9종·세션 커서 `after`·`Last-Event-ID` 복구). 정본은 코드 `crates/snap-core/src/server/stream/live_contract.rs`의 `LiveEvent`.

## 근거(선행 계획 잔여)

- 상위 06 계획 「기술 (확정)」·「UI 재현」 절(결정 94 스택, 결정 82 한 크레이트, 결정 90 컴포넌트 규칙)을 이 세부 계획이 받는다.
- 선행 06-1 분석 결과: 3분할 레이아웃·승인 카드·뷰/로직 분리·가상화 관행.
- 선행 06-2: SSE 스트림 계약(이벤트 9종·세션 커서·복구)이 확정돼 있어야 붙을 수 있다. 정본은 코드 `crates/snap-core/src/server/stream/live_contract.rs`의 `LiveEvent`.
- 리서치: `.local/research/2026-12-21-06-frontend.md`(프론트 후보 11종), `.local/research/06-analysis/ui-survey/`(관행).

## 범위(In)

- Tauri 셸 배선: 코어 프로세스(Rust)가 `snap-core`를 링크하고 기존 Axum 라우터를 같은 프로세스에서 띄운다(사이드카 불필요). 프론트는 SolidJS + Vite를 Tauri 정적 웹 호스트에 붙인다.
- 3분할 레이아웃: 좌측 세션 목록 / 중앙 대화 / 우측 토글 패널 자리. 레이아웃 상태(열 너비·패널 열림)는 단일 객체로 빼고 하드코딩 분할을 쓰지 않는다(결정 90 원칙 계승).
- 중앙 대화: SSE 실시간 델타 수신·그리기. 대화 목록은 가상화 + 꼬리 행 비가상화.
- 도구 카드: `tool_call`·`tool_result`를 카드(이름·대상·결과 한 줄)로 표시하고 loading/completed/error 3상태를 둔다(Cursor 패턴 10).
- 승인 카드: 컴포넌트 1개를 kind 분기로 재사용. kind는 코드가 보내는 값만 쓴다 — 스트림은 `key`·`description`만 싣고(`live_contract.rs`의 `ApprovalRequest`), 규칙 동작 키는 `command-run`·`file-write`·`file-edit`(`consts/rules.rs`)다. "계획·질문·비밀"은 재현 대상 앱의 관행일 뿐 snap에는 kind 열거형이 없다(리서치 확인 2026-12-23). Esc=취소·포커스 트랩은 Claude localExecConsent 관행(패턴 3).
- interrupt 버튼: 실행 멈춤 요청.
- 중간 지시 큐 상태: 입력창 가까이에 쌓인 개수와 거부 이유 표시. 큐 동작(시작 전 수정·취소)은 caprock·spartito·vibe-kanban 관행(결정 97).
- 이미지 첨부 표시(결정 84·87): `read_file`이 png·jpeg·gif·webp를 멀티모달 블록으로 첨부하면 대화가 그 이미지를 표시한다.
- 컨텍스트 푸터: "지금 적용되는 것만" 보여 준다(openorchestrator 관행).
- 재접속 복구: `Last-Event-ID`로 이어서 받는다.
- 좌측 패널 접기/펼치기 + 좌·우 경계 드래그 리사이즈(결정 96, 재배열로 T4 — "미루기"가 아니라 실행 순서 앞자리에 넣었다).

### 결정 97로 추가된 범위 (2026-12-24)

- 입력창 + 첫 턴 전송: 프롬프트 입력(상태기계), Enter 전송(`POST /sessions/{id}/turn`), 실행 중 전송은 큐(결정 83).
- 세션 생성·선택 UI: `POST /sessions`·`GET /session/{id}`로 새 세션 만들기, 좌측 목록에 세션 표시·선택, 신원(상태) 표시(matrix 패턴 8).
- 자동 스크롤(꼬리 추적) + 스크롤 잠금: 사용자가 위로 올리면 잠금, 아래로 돌아오면 해제.
- 큐 동작 완성: 시작 전 수정·취소(06-2 큐 계약 범위 안의 동작만).
- stop 후 재지시: interrupt 뒤 같은 세션에서 다시 지시(`POST /session/{id}/continue` 경로).
- 대화 내 검색: 현재 세션 대화에서 찾기(claude-desktop find-in-page 관행).
- 키보드 단축키 표: 전송·interrupt·세션 전환·패널 토글(방어적 키바인딩, herdr 관행). 엔진은 결정 99로 caption-studio 단축키 엔진을 계승한다.
- 실행 상태 표시 + 재시도 버튼: 턴 진행 중/대기/완료 인디케이터, 실패 시 재시도(Cursor 패턴 11 참고).

### 결정 98로 추가된 범위 (2026-12-24)

- 설정 표시·변경 최소형: 현재 적용된 설정 나열 + 큐 깊이(`agent.queue_depth`)+옵트인 설정(음성 정제·슬립 방지) 토글. 저장 경로는 기존 `snap.jsonc`·`credentials.jsonc` 파일 그대로.
- 커맨드 팔레트: 세션 전환·패널 토글·설정 열기 등 명령 검색 실행(T10 단축키와 묶음).
- 입력창 파일 드래그 앤 드롭 + 붙여넣기 첨부(N9): vibe-kanban `useDropzone` 관행. 첨부와 표시는 T12가 함께 다룬다.
- 세션 이름 변경 + 아카이브(N10): vibe-kanban `RenameSessionDialog`·paseo undo 관행. 아카이브 서버 경로 없으면 멈춤으로 올린다.
- 작업 결과 복사 버튼 + 복사 토스트(N11): Cursor·herdr 관행.
- 토스트 알림 체계(N12): openorchestrator·shep 관행(info/error 자동 소멸).
- 빈 상태(empty state) 안내(N13): 세션 0개일 때 "무엇을 할지" 안내(vibe-kanban placeholder 관행).

## 비범위(Out)

- 서버 엔드포인트 수정(06-2가 끝낸 계약만 사용). 새 엔드포인트가 필요하면 결정으로 먼저 세운다.
- 우측 패널 5탭 내용(06-4), 음성 입력(06-5), `snap ui` 통합·설치·업데이트(06-6).
- 첫 오픈 후 언마운트(상태 보존형 토글은 06-4에서 패널을 붙일 때 함께 확인).
- Tauri 트레이·알림·자동 업데이트(06-6에서 판단).
- 우선순위 레인(패턴 7), 알림 트레이(패턴 10) — feature-parity.md D열. 커맨드 팔레트는 결정 98로 반영됨.
- 온보딩 플로우: snap은 첫 실행이 설정 파일 생성이라 대상이 적다. 필요해지면 결정으로 다시 세운다.
- 멀티 에이전트·위임·세션 간 대화(07~10), 클라우드 에이전트 상태(03-9).

## 설계 요약

- 프론트 화면은 SolidJS 컴포넌트로 쓴다. 코어 프로세스에는 UI 코드를 넣지 않는다(서버·코어 역할 유지).
- 폴더 구조 정본은 결정 100: `main.tsx` 아래에 `constants/`, `types/`, `components/`(재사용 공통
  컴포넌트), `view/`(화면 조립), `state/`, `services/`, `tests/`만 두며, 함수는 화살표 함수 상수,
  타입은 `*.types.ts`, 상수는 `*.constants.ts`로 분리한다.
- 뷰/로직 분리는 결정 90 원칙을 그대로 쓴다: 컴포넌트 파일은 뷰만, store·파싱·전송은 별도 모듈, 시험은 변경 이유별로 나눈다(PROJECT_RULES 개발 규칙과 같은 기준).
- 레이아웃 상태 객체 하나는 열 너비·패널 열림·선택 세션을 갖고, 하드코딩 분할 비율을 쓰지 않는다.
- SSE 수신을 한 store에 모으고 컴포넌트는 그 상태를 읽기만 한다. 뷰가 네트워크를 만지지 않게 한다.
- 승인 카드 1개에 kind 분기를 둔다. kind마다 별도 컴포넌트를 만들지 않는다(t3code·Codex 관행).
- 금지: 서버 계약 임의 변경, 06-1 분석 재실행, 07~10 기능.

## 착수 전 점검 항목 표

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `harness/HARNESS.md` | 5절 6원칙 | 승인 전에는 문서만 쓴다 | 확인 (2026-12-22) | 해당 없음 |
| `.local/research/2026-12-23-tauri-solidjs-stack.md` | Tauri 배선·SolidJS·터미널·WebGPU·번들(공식 자료 열람 34건) | 의존 652크레이트 감수, WebView2 WebGPU 실측(06-5) | 확인 (2026-12-23) | 결정 94 |
| `docs/plans/06-ui.md` | 「기술 (확정)」 절(2026-12-23 재확정) | Tauri + SolidJS, Electron·Dioxus 미사용 | 확인 (2026-12-23) | 결정 94 |
| `.local/research/06-analysis/ui-survey/ui-matrix.md` | 3분할·승인 카드·뷰/로직 분리 관행 | 레이아웃 상태 객체, 카드 kind 분기 | 확인 (2026-12-22) | 결정 90 |
| `docs/tasks/06/01-study-inspect/T2-compare.md` | 이미지 첨부·큐 표시 관행 | 첨부 이미지 표시, 큐 상태 표시 | 확인 (2026-12-22) | 결정 84·87·88 |
| `.local/research/06-analysis/ui-survey/` 18종 + `ca-flow-matrix.md` | 기능 대조(입력창·세션 생성·스크롤·큐 동작·검색·단축키 등) | 결정 97의 추가 범위 10건, 반영 안 함 목록 | 지시 (2026-12-24) | 결정 97 |
| `docs/tasks/06/03-dioxus-client/feature-parity.md` | 대조표 유지·확장 규칙 | 이후 새 기능 요청도 이 표 먼저 확인 | 작성 (2026-12-24) | 결정 97 |

## 리스크

- ~~Tauri 의존 추가 후 실제 `cargo tree`·컴파일 시간이 미실측이다~~ **T1 실측 완료(2026-12-23)**: `snap-app` 고유 크레이트 425개(Tauri 추가 전 기준선 286 → 추가분 약 139), 디버그 실행 파일 58,831,360바이트(약 56.1MiB). 결정 26 충돌은 리서치 추정치(652크레이트)보다 의존 추가분은 작지만, 디버그 무게가 크다 — 릴리스 프로필 최적화는 06-6에서 실측한다. `cargo deny check`는 T1 범위 밖(커밋 전 점검).
- Windows는 WebView2, Linux는 webkit2gtk라 렌더 차이가 날 수 있다. 게이트 3종을 양쪽 OS로 도는 것과 별개로, 화면 확인을 양쪽에서 한다.
- 가상화 + 꼬리 비가상화 조합이 대화 길이에 따라 어긋날 수 있다. 짧은 세션·긴 세션 양쪽을 시험으로 확인한다.
- 세션 목록 조회 경로가 약하다: 현재 서버에 `GET /sessions`(목록)가 없고 `GET /session/{id}`(단건 지목)만 있다. 좌측 목록을 실제로 채우려면 목록 경로가 필요할 수 있다. T6에서 코드 확인 후 서버 변경이 필요하면 결정으로 먼저 세운다(비범위 "서버 엔드포인트 수정"과 충돌 가능).
- 범위가 넓어졌다(결정 97·98로 T3 재검증 2단계 + T4~T13). 각 작업은 "한 번 위임 + 한 번 리뷰" 기준(결정 93 계승)을 지킨다.

## 작업계획

| 단계 | 범위 | 금지 | 산출물 | 검증 명령 |
|---|---|---|---|---|
| T1 | Tauri 2.13.1 + SolidJS 배선(코어 임베드, Axum 동시 구동, Vite 프론트) | 사이드카, 서버 계약 변경 | 앱 골격(창이 뜨고 서버가 붙음) | `cargo build`, `npm run build`, 게이트 3종, 의존 실측 기록 |
| T2 | 3분할 레이아웃 + 레이아웃 상태 객체 | 하드코딩 분할 비율, 우측 패널 내용 | 3분할 화면 | 브라우저(웹뷰)에서 열 너비·패널 자리 확인 |
| T3 | SSE 수신 store + 중앙 대화 스트림 렌더 | 뷰가 네트워크 직접 호출 | 대화 표시 | SSE 델타 수신·순서 확인 |
| T4 | 좌측 패널 접기/펼치기 + 좌·우 경계 드래그 리사이즈(결정 96) | 하드코딩 분할, 상태 객체 밖 너비 저장 | 접기 토글·드래그 경계 | 좌측 접기/펼치기, 경계 드래그로 너비 변화 확인 |
| T5 | 입력창 + 첫 턴 전송(입력 상태기계, Enter 전송, 실행 중 큐 전송) + 파일 드래그 앤 드롭·붙여넣기 첨부 경로(N9) | 큐 규칙 변경(06-2 소유) | 입력창 동작 | 프롬프트 전송 → 턴 실행, 실행 중 전송 → 큐, 파일 드롭·붙여넣기 |
| T6 | 세션 생성·선택 UI(`POST /sessions`, 좌측 목록, 신원 표시) + 이름 변경·아카이브(N10) + 빈 상태 안내(N13) | 서버 계약 변경 | 세션 목록·생성·선택·관리 | 새 세션 생성 → 목록 표시 → 선택 전환, 이름 변경·아카이브, 빈 목록 안내 |
| T7 | 자동 스크롤(꼬리 추적) + 스크롤 잠금 + 실행 상태 표시 + 재시도 버튼 + 토스트 알림 체계(N12) | - | 대화 읽기 동작 | 델타 도착 시 꼬리 추적, 위로 올리면 잠금, 토스트 표시 |
| T8 | interrupt 버튼 + 큐 개수·거부 이유 표시 | 큐 규칙 변경(06-2 소유), 진행 중 취소 구현 | 멈춤·큐 표시 | interrupt 요청, 큐 개수 표시 |
| T9 | 큐 동작 완성(시작 전 수정·취소) + stop 후 재지시(이어 가기) | 큐 규칙 변경 | 큐 관리 동작 | 큐 항목 수정·취소, interrupt 후 재지시 |
| T10 | 대화 내 검색 + 키보드 단축키 표(전송·interrupt·전환·토글) + 커맨드 팔레트(결정 98) | - | 검색·단축키·팔레트 | 검색어 일치 이동, 단축키 동작, 팔레트 명령 실행 |
| T11 | 도구 카드(3상태) + 승인 카드(kind 분기 1개, Esc=취소·포커스 트랩) + 작업 결과 복사 버튼(N11) | 카드별 별도 컴포넌트, 승인 모델 변경 | 도구·승인 표시 | 도구 호출 표시, 승인 요청 회신, 복사 + 토스트 |
| T12 | 이미지 첨부 표시 + 컨텍스트 푸터 | 이미지 상한 규칙 변경 | 첨부 표시 | `read_file`로 png 읽으면 이미지 표시 |
| T13 | 설정 표시·변경 최소형(결정 98): 적용된 설정 나열 + 큐 깊이·옵트인 토글 | 설정 파일 형식 변경, 서버 계약 변경 | 설정 화면 | 설정 표시, 토글 변경 → 파일 반영 |
| T-FIN | 구조 점검 | - | 구조 점검 표 | 커밋되지 않은 모든 파일 표 작성 |

작업 순서 정본은 [tasks.md](tasks.md) 「작업 순서」 절이다. 번호가 곧 실행 순서이며, 뒤로 미루는 작업은 없다. T3 재검증은 새 번호를 만들지 않고 T3 한 개를 두 번 거친다 — T5 전에 입력 없는 재실행, T5 뒤 "전송 → 델타 수신 → 승인 회신 → 재개" 실제 흐름 판정(통과해야 T3 완료). T9(큐 동작·재지시)는 T8(interrupt 표시)를 선행으로 둔다.

주의(2026-12-24 갱신): `ui/src`가 비워져 T2·T3 프론트 코드가 없는 상태로 되돌아왔다(사용자 지시: 백지 재구현). T3은 코드를 다시 만든 뒤 입력 없는 재실행을 거쳐, T5가 끝나면 실제 턴 흐름("승인 회신→턴 재개")로 최종 판정한다.

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `crates/snap-app/` | Tauri 코어 배선(앱 생성, Axum 점화, 웹뷰) | 완료 (T1, 2026-12-23) |
| `crates/snap-core/src/lib.rs` | 클라이언트 모듈 추가 | 계획 |
| `ui/src/` | SolidJS 프론트(레이아웃·대화·카드·store) | 비움 → 재구현 (2026-12-24 백지 재구현 결정) |
| `docs/tasks/06/03-dioxus-client/T1-tauri-wiring.md` | T1 라운드 보고 | 완료 |
| `docs/tasks/06/03-dioxus-client/T2-layout.md` | T2 라운드 보고 | 재작업 |
| `docs/tasks/06/03-dioxus-client/T3-chat-stream.md` | T3 라운드 보고(코드 소멸 → 재구현) | 재작업 |
| `docs/tasks/06/03-dioxus-client/T4-collapse-resize.md` | T4 라운드 보고 | 완료 (r4 PASS, 2026-12-25) |
| `docs/tasks/06/03-dioxus-client/T5-prompt-input.md` | T5 라운드 보고 | 완료 (r2 PASS, 2026-12-25) |
| `docs/tasks/06/03-dioxus-client/T6-session-list.md` | T6 라운드 보고 | 계획 |
| `docs/tasks/06/03-dioxus-client/T7-autoscroll-status-toast.md` | T7 라운드 보고 | 계획 |
| `docs/tasks/06/03-dioxus-client/T8-interrupt-queue.md` | T8 라운드 보고 | 계획 |
| `docs/tasks/06/03-dioxus-client/T9-queue-actions-resume.md` | T9 라운드 보고 | 계획 |
| `docs/tasks/06/03-dioxus-client/T10-search-shortcuts-palette.md` | T10 라운드 보고 | 계획 |
| `docs/tasks/06/03-dioxus-client/T11-tool-approval-copy.md` | T11 라운드 보고 | 계획 |
| `docs/tasks/06/03-dioxus-client/T12-image-context.md` | T12 라운드 보고 | 계획 |
| `docs/tasks/06/03-dioxus-client/T13-settings.md` | T13 라운드 보고 | 계획 |
| `docs/tasks/06/03-dioxus-client/T-FIN-structure-check.md` | T-FIN 구조 점검 표 | 계획 |
| `docs/tasks/06/03-dioxus-client/feature-parity.md` | 기능 대조표(정본) | 진행 |

## DoD

- 앱이 뜨고 코어 프로세스의 Axum 서버에 붙은 3분할 레이아웃이 보인다(좌측 세션 목록·중앙 대화·우측 패널 자리).
- 입력창에서 프롬프트를 보내 턴이 실행되고, 실행 중 보낸 지시는 큐에 들어간다. 파일 드래그 앤 드롭·붙여넣기로 첨부할 수 있다.
- 새 세션을 만들고 좌측 목록에서 선택해 전환할 수 있다. 세션 이름을 바꾸고 아카이브할 수 있다. 세션이 0개면 빈 상태 안내가 뜬다.
- SSE 실시간 델타가 대화에 순서대로 그려진다(짧은 세션·긴 세션 양쪽). 사용자가 위로 스크롤하면 꼬리 추적이 멈추고 아래로 돌아오면 다시 따라간다.
- 도구 호출이 카드로 표시되고, 승인 요청이 kind 분기 카드 하나로 나온다. 회신하면 턴이 재개된다. 카드 결과를 복사할 수 있고 복사 토스트가 뜬다.
- interrupt 버튼과 큐 상태 표시가 동작하고, 큐 항목을 시작 전에 수정·취소할 수 있다. interrupt 뒤 같은 세션에서 다시 지시할 수 있다.
- 대화 검색이 동작하고 단축키(전송·interrupt·전환·토글)가 표대로 동작한다. 커맨드 팔레트로 세션 전환·토글·설정 열기를 명령으로 실행할 수 있다.
- `read_file`로 png를 읽으면 대화가 이미지를 표시한다.
- 좌측을 접고 펼칠 수 있고, 경계를 드래그해 너비가 변하며 그 값이 상태 객체에서 온다.
- 설정 화면에서 현재 적용된 설정을 보고 큐 깊이·옵트인 설정을 토글할 수 있고, 그 값이 설정 파일에 반영된다.
- 레이아웃 상태가 단일 객체에 있고 하드코딩 분할이 없다.
- 게이트 3종(Windows·WSL 각 1회) 통과.
- 리뷰 PASS.