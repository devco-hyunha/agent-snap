# 09-integration `snap ui` 통합 + Tauri 앱 완성 + 전체 검증: 상세 기획

- 상태: 계획 (결정 112로 `09-integration` 재정렬, 2027-01-02 문서 충돌 5건 정합 및 Tauri 누락 보강)
- 상위 문서: [../../06-ui.md](../../06-ui.md) · 대조표: [../parity-checklist.md](../parity-checklist.md)
- 선행: `07-core-runtime-wiring` → `08-context-memory-engine` → `maintenance/06/ux-parity` 완료 후 착수 (`10-voice`보다 먼저 진행)

## 목적

서버·클라이언트·우측 패널을 Tauri 내장 Axum 데스크톱 앱(`crates/snap-app`)과 `snap ui` 명령 하나로 통합한다(결정 94). 상위 `06-ui.md`에 잡힌 **런타임 다국어·멀티 워크스페이스·터미널 다중 탭·알림 트레이(결정 98)**와 **Tauri 데스크톱 앱 실사용 보완(기동 오류 UX·포트 폴백·네이티브 다이얼로그·창 상태/종료 정리·OS 알림·CSP/메뉴)**, 슬립 방지 옵트인(결정 87), 번들/로딩 실측, 이관 검증 8건을 모두 마감한다.

## 근거(선행 계획 잔여 및 정합)

- 상위 `06-ui.md` AC 6·세부 플랜 표와 결정 87(슬립 방지)·결정 94(Tauri 내장 Axum)·결정 98(알림 트레이)·결정 112(순서 재정렬: `09-integration` → `10-voice`)를 정본으로 반영한다.
- 2027-01-02 정합: `tauri.conf.json` 개발 포트(`55345`)는 이미 코드에 반영됨(`ui/`는 `npm` 스크립트 기준). `09-integration`이 `10-voice` 선행이므로 음성 시나리오는 `10-voice` 완료 시점으로 이관한다.
- `docs/plans/06-ui/browser-test.md` 이관 LLM 대면 8건(`C3`·`C4`·`D3`·`D4`·`D5`·`E3`·`F1`·`F2`) 및 `J3`(WebView2 가속기 키·컨텍스트 손실)을 이 계획 T6에서 최종 확인한다.

## 범위(In)

- **T1 `snap ui` 통합 · 작업 폴더 · 멀티 워크스페이스 실전환 (`P-APP-01`, `P-UI-14`)**: `snap ui [경로]` CLI 런처, `snap-app` 내장 Axum 전달(`PathBuf::from(".")` 해소), `workspace.rs` 단일 경로 고정 해제(동적 허용 목록 + 세션별 `workspace_root` 고정, 결정 111), `tauri.conf.json` `beforeBuildCommand` 정합.
- **T2 기동 실패 UX · 포트 폴백 · 종료 정리 (`P-APP-01`, `P-APP-02`)**: `main.rs` 무음 종료 제거(오류 안내·초기 설정 온보딩), `55344` 포트 충돌 시 동적 포트 폴백·단일 인스턴스 포커스 전환, 앱 종료 시 내장 Axum graceful shutdown 및 PTY·LSP 자식 회수.
- **T3 네이티브 데스크톱 표면 · 보안 (`P-APP-03`, `P-APP-04`)**: 네이티브 다이얼로그(`tauri-plugin-dialog`: 폴더·파일·저장), 창 크기/위치 저장, 알림 트레이(결정 98) 및 OS 알림(승인 대기·턴 완료), 네이티브 메뉴·줌·DevTools 토글, 최소 허용 CSP 적용(`"csp": null` 제거), 외부 링크 OS 브라우저 위임, 내장 HTTPS 로컬 CA 안내.
- **T4 런타임 다국어 · 터미널 다중 탭 · 슬립 방지 (`P-CORE-13`, `P-UI-14`, 결정 87)**: `snap-core` `config.language` ↔ `locale/ko|en` 런타임 전환, 터미널 다중 탭, 장시간 작업 슬립 방지 옵트인(`GET/POST /settings` 영속화, Windows·WSL).
- **T5 번들 크기 · 초기 로딩 실측 (결정 94, `P-APP-05`)**: 추정 없이 실제 빌드 크기·초기 로딩 시간 실측 기록.
- **T6 전체 재현 시나리오(음성 제외 7종) + 이관 8건 + `J3` + 상위 `06-ui.md` AC 대조표 (`P-APP-05`)**.

## 비범위(Out)

- 음성 입력 및 음성 포함 종단 검증(`10-voice/`).
- A2UI(`11-a2ui/`), `Take control`·서브에이전트·패키징/업데이터·`wry` 자식 웹뷰 2차(`12-next-gen/`).
- 07 실사용 데이터 수집 이후 단계.

## 착수 전 점검 항목 표

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `harness/HARNESS.md` | 5절 6원칙 | 승인 전에는 문서만 쓴다 | 확인 (2026-12-22) | 해당 없음 |
| `docs/DECISIONS.md` | 결정 87·94·98·107·111·112 | Tauri 내장 Axum 정본, 알림 트레이·멀티 워크스페이스·슬립 방지·`10-voice` 선행 순서 반영 | 확인 (2027-01-02) | 결정 87·94·98·107·111·112 |
| `docs/plans/06-ui/parity-checklist.md` | `P-CORE-13`, `P-UI-14`, `P-APP-01`~`05` | Tauri 기동 오류·포트 폴백·다이얼로그·CSP·이관 8건 전부 편입 | 확인 (2027-01-02) | - |

## 작업계획

| 단계 | 범위 | 금지 | 산출물 | 검증 명령 |
|---|---|---|---|---|
| T1 | `snap ui` CLI + 내장 Axum 작업 폴더 전달 + 멀티 워크스페이스 실전환 + `beforeBuildCommand` 정합 | 기존 06-2 계약 파괴 | `snap ui`·멀티 워크스페이스 | `snap ui [경로]` 기동·폴더 전환 |
| T2 | 기동 오류 UX·포트 충돌 폴백·단일 인스턴스·graceful shutdown·PTY/LSP 회수 | 고아 프로세스·무음 종료 | 복구 UX·종료 정리 | 충돌/종료 시험(Windows·WSL) |
| T3 | 네이티브 다이얼로그·창 상태·알림 트레이·OS 알림·메뉴/줌/DevTools·CSP·외부 링크 | `"csp": null` 유지 | Tauri 데스크톱 표면 | 앱 실기동·CSP 콘솔 오류 0건 |
| T4 | `snap-core` 런타임 다국어 + 터미널 다중 탭 + 슬립 방지 옵트인(`GET/POST /settings`) | 슬립 방지 기본 켜기 | 다국어·멀티탭·슬립 설정 | 양쪽 OS 게이트·설정 영속 |
| T5 | 번들 크기·초기 로딩 실측 | 추정 수치 기록 | 실측 표 | 실제 빌드 수치 기록 |
| T6 | 7종 재현 시나리오 + `browser-test.md` 이관 8건 + `J3` + 상위 `06-ui.md` AC 대조표 | 음성 시나리오 혼입·AC 억지 채움 | 검증 보고서·AC 대조표 | 전체 시나리오 실행 |
| T-FIN | 구조 점검 | - | `T-FIN-structure-check.md` | 전수 표 + 독립 리뷰 PASS |

## DoD

- `snap ui`로 Tauri 내장 Axum 앱이 기동되고 멀티 워크스페이스·런타임 다국어·터미널 다중 탭·알림 트레이·슬립 방지 옵트인이 동작한다.
- 기동 실패 무음 종료·포트 충돌·`"csp": null`·종료 시 고아 프로세스가 모두 해소된다.
- 번들 크기·초기 로딩 실측, 7종 시나리오 + 이관 8건 + `J3`, 상위 `06-ui.md` AC 대조표가 완료된다.
- Rust 게이트 4종(Windows·WSL) 및 프론트 게이트 통과, 독립 리뷰 PASS.
