# 09-integration `snap ui` 통합 + Tauri 앱 완성 + 전체 검증: 상세 기획

- 상태: 완료 (2027-01-02 T1~T6·T-FIN 구현·실측·양쪽 OS 게이트 및 독립 리뷰 통과)
- 상위 문서: [../../06-ui.md](../../06-ui.md) · 대조표: [../parity-checklist.md](../parity-checklist.md) · 실측: [benchmark.md](benchmark.md) · AC 대조표: [ac-matrix.md](ac-matrix.md)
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

## 리서치 및 설계 근거

- 원문: `.local/research/2027-01-02-09-integration-tauri.md` · 색인: `docs/RESEARCH.md`
- **Tauri v2 공식 플러그인 5종 + 내장 트레이(결정 126)**: `tauri-plugin-dialog`·`single-instance`·`notification`·`opener`·`window-state` 모두 자체 라이선스 `Apache-2.0 OR MIT`(전이 의존은 T3 추가 직후 `cargo deny check` 실측). `single-instance`는 `Builder` 첫 번째 플러그인 등록 필수, `window-state`는 Rust 자동 복원만 사용해 JS 권한 표면 최소화, Linux `libappindicator` 제약 대응으로 트레이 메뉴 최상단에 창 열기/숨기기 배치.
- **최소 허용 CSP 분리(결정 126)**: `tauri.conf.json`에 프로덕션 `csp`와 개발 `devCsp`를 분리해 `"csp": null` 제거(`script-src 'self'`, `object-src 'none'`, `base-uri 'self'`, CodeMirror 6·xterm.js v6용 `style-src 'self' 'unsafe-inline'`, 내장 Axum `127.0.0.1` 허용).
- **OS별 슬립 방지 직접 구현(결정 127)**: Windows는 `snap-core` 기존 `windows-sys`에 `Win32_System_Power`만 추가해 전용 OS 스레드 1개에서 `SetThreadExecutionState` 호출(단일 파일 `#![allow(unsafe_code)]`, `snap-app`은 `unsafe_code = "forbid"` 유지). Linux는 `systemd-inhibit --what=idle --mode=block cat` + `stdin` 파이프 EOF로 크래시 시 락 자동 해제, 비-systemd(WSL·컨테이너) 환경 안전 no-op 폴백.
- **분리 실행(결정 125) · 전역 런타임 다국어(결정 128)**: `snap ui [경로]`는 `snap-app --workspace <경로>` 실행, `snap-core` `locale` 33개 도메인은 전역 `AtomicU8` 언어 상태로 런타임 전환.

## 착수 전 점검 항목 표

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `harness/HARNESS.md` | 5절 6원칙 | 승인 전에는 문서만 쓴다 | 확인 (2026-12-22) | 해당 없음 |
| `docs/DECISIONS.md` | 결정 87·94·98·107·111·112·123 | Tauri 내장 Axum 정본, 알림 트레이·멀티 워크스페이스·슬립 방지·`10-voice` 선행 순서·Linux `webkit2gtk` IME 확인 반영 | 확인 (2027-01-02) | 결정 87·94·98·107·111·112·123 |
| `docs/plans/06-ui/parity-checklist.md` | `P-CORE-13`, `P-UI-14`, `P-APP-01`~`05` | Tauri 기동 오류·포트 폴백·다이얼로그·CSP·이관 8건 전부 편입 | 확인 (2027-01-02) | - |
| `crates/snap-cli`, `crates/snap-app` | `snap ui [경로]` 실행 구조 | 분리 실행(`snap ui` → `snap-app --workspace`, 단독 실행 병행) 확정 | 확인 (2027-01-02) | 결정 125 |
| `.local/research/2027-01-02-09-integration-tauri.md` | Tauri v2 공식 플러그인 5종 + 내장 트레이 + CSP | 공식 5종 일괄 + `tray-icon` + `csp`/`devCsp` 분리, `cargo deny check` 전이 의존 실측 조건 | 확인 (2027-01-02) | 결정 126 |
| `Cargo.toml`, `crates/snap-core/Cargo.toml` | 슬립 방지 구현 및 `unsafe_code` 경계 | Windows `windows-sys`(`snap-core` 단일 파일) + Linux `systemd-inhibit` + 비-systemd 폴백 | 확인 (2027-01-02) | 결정 127 |
| `crates/snap-core/src/locale/mod.rs` | `snap-core` 런타임 다국어 전환 범위 | 전역 `AtomicU8` + 33개 도메인 전체 런타임 전환 | 확인 (2027-01-02) | 결정 128 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| [T1-cli-launcher-workspace.md](../../../tasks/06/09-integration/T1-cli-launcher-workspace.md) | `snap ui` 통합 · 작업 폴더 · 멀티 워크스페이스 실전환 | 완료 |
| [T2-startup-fallback-shutdown.md](../../../tasks/06/09-integration/T2-startup-fallback-shutdown.md) | 기동 오류 UX · 포트 폴백 · 단일 인스턴스 · 종료 정리 | 완료 |
| [T3-native-surface-csp.md](../../../tasks/06/09-integration/T3-native-surface-csp.md) | 네이티브 데스크톱 표면 5종 플러그인 · 트레이 · CSP 보안 | 완료 |
| [T4-runtime-locale-multitab-sleep.md](../../../tasks/06/09-integration/T4-runtime-locale-multitab-sleep.md) | `snap-core` 런타임 다국어 · 터미널 다중 탭 · 슬립 방지 옵트인 | 완료 |
| [T5-bundle-startup-benchmark.md](../../../tasks/06/09-integration/T5-bundle-startup-benchmark.md) | 번들 크기 · 초기 로딩 실측 | 완료 |
| [T6-e2e-scenarios-ac-matrix.md](../../../tasks/06/09-integration/T6-e2e-scenarios-ac-matrix.md) | 7종 시나리오 + 이관 8건 + `J3` + 상위 `06-ui.md` AC 대조표 | 완료 |
| [T-FIN-structure-check.md](../../../tasks/06/09-integration/T-FIN-structure-check.md) | 양쪽 OS 게이트 · 전수 구조 점검 · 독립 리뷰 | 완료 |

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
