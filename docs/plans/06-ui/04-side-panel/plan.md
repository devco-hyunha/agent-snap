# 06-4 우측 패널 5탭: 상세 기획

- 상태: 계획
- 상위 문서: [../../06-ui.md](../../06-ui.md)
- 선행: 06-3 클라이언트(Tauri 2 + SolidJS, 결정 94)
- 브랜치: `feature/agent-side-panel`

## 목적

06-3이 자리를 잡아 둔 우측 패널에 5탭(파일·변경사항·터미널·브라우저·사이드 채팅)을 채운다(결정 91). 재현 대상 18종 중 14종이 가진 내장 터미널·diff·파일 뷰를 snap에 넣는 일이 여기 있다.

## 근거(선행 계획 잔여)

- 상위 06 계획 「재현 검토 결과」 절의 우측 패널 행(결정 86·91)과 「기술 (확정)」 절(결정 94 스택)을 이 세부 계획이 받는다.
- 선행 06-1 분석: 내장 터미널 14/18, diff 13/18, 파일 뷰 — 부족분 채우기 대상.
- 리서치: `.local/research/2026-12-22-06-terminal-editor.md`(터미널·뷰어·diff 관행), `.local/research/2026-12-23-tauri-solidjs-stack.md`(xterm.js + WebView2 실전 확인, WebView2 주의점).

## 범위(In)

스택은 결정 92를 따른다.

- 파일: 트리 + 읽기 전용 뷰어(자체 Rust — 서버에서 파일 내용을 상한 내로 읽고 프론트로 전달, JS 상호작용 0). 문법강조는 later. vibe-kanban식 최소형.
- 변경사항: diff 아코디언(파일별 묶음, `similar` 계산 + 자체 행 렌더) + 라인 인라인 코멘트(결정 87).
- 터미널: 렌더는 `@xterm/xterm` 6.0.0(MIT, JS), PTY는 `portable-pty`(Rust, 서버 코어에서 만들어 WebSocket 브리지)로 연결한다. **결정 94(2026-12-23)로 결정 92의 "대체안"인 xterm.js가 본 경로가 됐다** — Tauri + SolidJS로 가면서 JS 생태계 조합이 쉬워지고, dxterm(0.0.1·다운로드 13)의 신규성 리스크가 사라졌다. WebView2 안 동작은 실전 배포 프로젝트로 확인했다(공식 문서 명시 문장은 없음).
- 브라우저: iframe 최소형(주소 입력 + 페이지 표시). 차단 사이트는 "표시 불가"를 UI로 밝힌다.
- 사이드 채팅: 같은 세션의 별도 스레드 — 메인 대화를 건드리지 않고 곁길 질문·검토를 나누는 패널.

## 비범위(Out)

- Take control·Computer Use(결정 89: 에이전트 브라우저 제어·CUA는 뒤 단계).
- 내장 브라우저의 2차 확장(데스크톱 `wry` 자식 웹뷰) — 06-4는 iframe 최소형만.
- 문법강조·에디터(읽기 전용만).
- 음성 입력(06-5), `snap ui` 통합(06-6).

## 설계 요약

- 5탭은 우측 패널의 탭 컴포넌트 아래에 각각 붙인다. 탭 전환만 패널이 알고, 각 탭 내용은 자기 모듈이 owns한다.
- 파일·diff는 서버에서 계산해 보낸다(파일 내용·diff 결과). 클라이언트는 그린다만.
- 터미널은 서버가 `portable-pty`로 PTY를 만들고 WebSocket으로 브리지한다. 렌더는 `@xterm/xterm`(JS, WebView2 안). 스크롤백 소유권은 xterm.js에 둔다.
- 브라우저는 iframe 최소형이다. 주소 입력과 페이지 표시만, 에이전트 제어는 없다.
- 사이드 채팅은 메인 세션의 턴을 건드리지 않는 별도 스레드로 간다. 서버 형상(서브 세션 재사용 vs 별도 루프)은 T5에서 확정하고 이 문서에 남긴다.
- 금지: 06-1 분석 재실행, Take control, 07~10 기능.

## 착수 전 점검 항목 표

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `harness/HARNESS.md` | 5절 6원칙 | 승인 전에는 문서만 쓴다 | 확인 (2026-12-22) | 해당 없음 |
| GitHub 원본 소스·릴리스 | xterm.js 6.0.0, portable-pty 0.9.0, similar 3.3.0, wry 0.58.2(리서치 확인표) | MIT·Apache-2.0, 전부 allow 목록 안. xterm.js + WebView2 조합은 실전 배포 프로젝트로 확인 | 확인 (2026-12-23) | 결정 94 |
| `docs/plans/06-ui.md` | 「재현 검토 결과」 절의 우측 패널 행·「세부 플랜」 표 04 행 | 5탭 구성·터미널 xterm.js급·사이드 채팅 | 확인 (2026-12-22) | 결정 86·91 |
| `.local/research/06-analysis/ui-survey/` | 내장 터미널 14/18, diff 13/18 | 파일·diff·터미널을 부족분으로 우선 | 확인 (2026-12-22) | - |
| 결정 89 | Take control·CUA 범위 | 브라우저는 iframe 최소형만, 제어는 뒤 단계 | 확인 (2026-12-22) | 결정 89 |

## 리스크

- **WebView2 렌더 차이는 남아 있다**: Windows는 WebView2(Chromium)·Linux는 webkit2gtk라 xterm.js 결과가 OS별로 갈릴 수 있다. 양쪽에서 80x24·스크롤백·입력·리사이즈를 확인하고 결과를 plan.md에 남긴다. WebView2는 브라우저 가속기 키(F5·Ctrl+R 등)를 삼킬 수 있어 앱에서 꺼야 하고, WebGL addon은 컨텍스트 손실 복구 처리가 필요하다(실전 프로젝트 확인 사항).
- PTY WebSocket 브리지는 세션 해제와 종료가 어긋나면 고아 프로세스가 남는다. 종료 정리를 T2에 넣고 확인한다.
- iframe 브라우저는 Same-Origin Policy로 대부분 사이트가 깨진다. 차단 문구를 UI로 밝히고, 우회는 2차 `wry`로 미룬다(결정 89).
- 사이드 채팅이 메인 세션의 컨텍스트를 건드리면 대화가 섞인다. 스레드 격리를 T5에서 확인한다.

## 작업계획

| 단계 | 범위 | 금지 | 산출물 | 검증 명령 |
|---|---|---|---|---|
| T1 | 5탭 골격 + 탭 전환 | 각 탭 내용 하드코딩 | 5탭 패널 | 브라우저에서 탭 전환 확인 |
| T2 | 터미널: xterm.js + portable-pty WebSocket 브리지 | dxterm 도입(결정 94로 기각) | 내장 터미널 | 명령 입출력, 80x24·스크롤백·입력·리사이즈 확인 |
| T3 | 파일: 트리 + 읽기 전용 뷰어 | 문법강조·에디터 | 파일 뷰 | 트리 표시, 파일 내용 표시 |
| T4 | 변경사항: diff 아코디언 + 인라인 코멘트 | diff 계산 클라이언트 쪽으로 옮기기 | diff 표시 | diff 표시, 코멘트 세션 전달 |
| T5 | 사이드 채팅(별도 스레드) + 서버 형상 확정 | 메인 세션 턴 건드리기 | 사이드 채팅 | 곁길 대화 왕복, 메인 턴과 섞이지 않음 |
| T6 | 브라우저: iframe 최소형 | Take control·Computer Use | 브라우저 탭 | 주소 입력·페이지 표시, 차단 안내 |
| T-FIN | 구조 점검 | - | 구조 점검 표 | 커밋되지 않은 모든 파일 표 작성 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `crates/snap-core/src/client/panel/` | 우측 패널 5탭(터미널·파일·diff·브라우저·사이드 채팅) | 계획 |
| `crates/snap-core/src/server/listener/routes.rs` | 확장(파일 읽기·diff·PTY WebSocket 라우트 배선) | 계획 |
| `crates/snap-core/src/server/session/routes.rs` | 확장(사이드 채팅 스레드 라우트) | 계획 |
| `docs/tasks/06/04-side-panel/T1-panel-tabs.md` | 라운드 보고 | 계획 |
| `docs/tasks/06/04-side-panel/T2-terminal.md` | 라운드 보고(4가지 조건 결과 포함) | 계획 |
| `docs/tasks/06/04-side-panel/T3-file-viewer.md` | 라운드 보고 | 계획 |
| `docs/tasks/06/04-side-panel/T4-diff-comments.md` | 라운드 보고 | 계획 |
| `docs/tasks/06/04-side-panel/T5-side-chat.md` | 라운드 보고 | 계획 |
| `docs/tasks/06/04-side-panel/T6-browser-tab.md` | 라운드 보고 | 계획 |
| `docs/tasks/06/04-side-panel/T-FIN-structure-check.md` | 구조 점검 표 | 계획 |

## DoD

- 우측 패널에 5탭이 있고 전환된다.
- 내장 터미널에서 명령 입출력이 동작한다(4가지 조건 확인 결과와 함께).
- 파일 트리·읽기 전용 뷰어가 동작한다.
- 변경사항이 diff 아코디언으로 표시되고 인라인 코멘트가 세션으로 간다.
- 사이드 채팅이 메인 턴에 섞이지 않고 왕복한다.
- 브라우저 탭에서 주소 입력·페이지 표시가 되고, 차단 사이트는 "표시 불가"를 보여준다.
- Take control이 없다.
- 게이트 3종(Windows·WSL 각 1회) 통과.
- 리뷰 PASS.
