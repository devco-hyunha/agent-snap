# 09-integration `snap ui` 통합 + Tauri 앱 완성: 작업 목록

- 상태: 완료 (2027-01-02 T1~T6·T-FIN PASS)
- 상위: [plan.md](plan.md) · [spec.md](spec.md)
- 점검 항목 표 정본 포인터: [plan.md](plan.md) `## 착수 전 점검 항목 표` 절.
- 착수 조건: `07-core-runtime-wiring`·`08-context-memory-engine`·`maintenance/06/ux-parity` 완료 PASS.

## T1: `snap ui` 통합 · 작업 폴더 · 멀티 워크스페이스 실전환

- 근거: spec AC 1·5, 결정 94·111.
- 범위: `snap ui [경로]` CLI 명령 추가, `snap-app` 내장 Axum 작업 폴더 전달, `workspace.rs` 동적 허용 목록 + 세션별 `workspace_root` 고정, `tauri.conf.json` `beforeBuildCommand` 정합.
- 확인: `snap ui [경로]` 기동 및 멀티 워크스페이스 전환 동작, 양쪽 OS 게이트 통과.

## T2: 기동 오류 UX · 포트 폴백 · 종료 정리

- 근거: spec AC 2·3.
- 범위: `main.rs` 무음 종료 제거(오류 안내·온보딩), 포트 충돌 시 동적 포트 폴백·단일 인스턴스 포커스, 내장 Axum graceful shutdown 및 PTY·LSP 자식 회수.
- 확인: 오류/충돌 복구 및 종료 후 고아 프로세스 0건(Windows·WSL).

## T3: 네이티브 데스크톱 표면 · CSP 보안

- 근거: spec AC 4, 결정 98.
- 범위: `tauri-plugin-dialog`, 창 상태 저장, 알림 트레이·OS 알림(승인 대기·턴 완료), 네이티브 메뉴·줌·DevTools 토글, 최소 허용 CSP 적용, 외부 링크 OS 브라우저 위임, 내장 HTTPS 로컬 CA 안내.
- 확인: 다이얼로그·트레이·알림·외부 링크 동작 및 CSP 위반 0건.

## T4: 런타임 다국어 · 터미널 다중 탭 · 슬립 방지 옵트인

- 근거: spec AC 5, 결정 87.
- 범위: `snap-core` `config.language` ↔ `locale/ko|en` 런타임 전환, 터미널 다중 탭, 슬립 방지 옵트인(`GET/POST /settings` 영속화, 기본 꺼짐).
- 확인: 언어 전환·다중 탭·슬립 방지(켬/끔, Windows·WSL) 동작.

## T5: 번들 크기 · 초기 로딩 실측

- 근거: spec AC 6, 결정 94.
- 범위: 실제 빌드 번들 크기·초기 로딩 시간 실측 표 기록(추정 금지).
- 확인: 실측 수치 표 작성.

## T6: 전체 재현 시나리오(7종) + 이관 8건 + `J3` + 상위 `06-ui.md` AC 대조표

- 근거: spec AC 7·8, 결정 112.
- 범위: 대화·승인·interrupt·중간 지시·복구·우측 패널 5탭·이미지 7종 + `browser-test.md` 이관 8건(`C3`·`C4`·`D3`·`D4`·`D5`·`E3`·`F1`·`F2`) + `J3` 검증, 상위 `06-ui.md` AC 대조표 작성(음성은 `10-voice` 이관 명시).
- 확인: 전체 시나리오 통과 및 AC 대조표 작성.

## T-FIN: 구조 점검

- 범위: 미커밋 전체 작업 파일 구조 점검(`docs/tasks/06/09-integration/T-FIN-structure-check.md`) 및 독립 리뷰 PASS.
- 확인: 위반 0건, Rust 게이트 4종(Windows·WSL)·프론트 게이트 통과.

## 잔여

- 음성 입력 및 음성 포함 종단 시나리오 검증: 결정 112에 따라 `docs/plans/06-ui/10-voice/`로 이관.
- WebView2 실 GUI 대면 `J3` 수동 키 확인 및 Linux `webkit2gtk` IME 동작(결정 123): GUI 환경 수동 점검 및 `10-voice` WebView2 실측 단계에서 병행 확인.
- A2UI(`11-a2ui/`), `Take control`·패키징/업데이터(`12-next-gen/`): 후속 로드맵 이관.
