# 09-integration `snap ui` 통합 + 전체 검증: 상세 기획

- 상태: 계획 (결정 112로 `09-integration`으로 재정렬, `08-context-memory-engine` 후속·`10-voice` 선행)
- 상위 문서: [../../06-ui.md](../../06-ui.md)
- 선행: 02 서버, 03 클라이언트, 04 우측 패널, 유지보수 `stability-fix`, `05-rich-ux`, `06-ux-polish`

## 목적

06-2~06-5로 나온 서버·클라이언트·우측 패널·음성을 Tauri 내장 Axum 데스크톱 앱(`crates/snap-app`)과 `snap ui` 명령 하나로 묶는다(결정 94). 작업 폴더(프로젝트 경로) 선택/CLI 인자 전달, `tauri.conf.json` 개발 설정 정합, 장시간 작업 슬립 방지 옵트인(`GET/POST /settings` 확장, 결정 87)을 마무리하고 전체 재현 시나리오와 상위 06 AC를 닫는다.

## 근거(선행 계획 잔여)

- 상위 06 계획 「UI 재현」 절·「AC」 절과 결정 87(슬립 방지 옵트인)·결정 94(Tauri 내장 Axum)을 이 세부 계획이 받는다.
- 선행 06-2~06-5: 각 세부 PASS가 끝나야 묶을 것이 모인다.
- 기존 `crates/snap-app/`(내장 Axum 점화·Tauri 창 실행)과 `crates/snap-cli/src/main.rs`(CLI 명령 등록 자리). 현재 `crates/snap-app/src/setup.rs`는 프로젝트 경로가 `PathBuf::from(".")`로 고정돼 있고, `crates/snap-app/tauri.conf.json`은 포트(`5173`)·명령(`npm run dev`)이 `ui/vite.config.ts`(`55345`·`pnpm dev`)와 어긋나 있어 이 계획에서 정합을 맞춘다.

## 범위(In)

- `snap ui` 명령: Tauri 데스크톱 앱(`crates/snap-app`)을 실행해 코어에 내장한 Axum 서버를 띄우고 웹뷰 창을 연다(결정 94).
- 작업 폴더(프로젝트 경로) 전달: CLI 인자 또는 앱 내 폴더 선택으로 프로젝트 경로를 `snap-app` 내장 서버에 전달한다(`PathBuf::from(".")` 고정 해소).
- `tauri.conf.json` 정합: 개발 서버 포트를 `55345`(`ui/vite.config.ts` 일치), `beforeDevCommand`를 `pnpm dev`로 맞춘다.
- 종료 정리: 앱 창 종료 시 내장 Axum 서버 태스크·PTY 등 리소스를 깨끗이 정리한다.
- 슬립 방지(결정 87): 장시간 작업 중 OS 절전 차단을 **옵트인 설정**으로만 제공하고, `GET/POST /settings` 서버 저장 확장으로 영속화한다(결정 107 범위 확장).
- 번들 크기·초기 로딩 실측(06-1에서 안 한 항목을 여기서 한 번 재고, 결정 94 감수 기준과 크게 벗어나면 다시 정한다).
- 전체 재현 시나리오 검증: 대화·승인·interrupt·중간 지시·우측 패널 5탭·음성·이미지를 한 번에 확인.
- 상위 06 AC 대조표 작성([../../06-ui.md](../../06-ui.md) `## AC` 항목마다 어느 세부·어떤 검증으로 열렸는지).

## 비범위(Out)

- Take control·Computer Use(결정 89).
- 컨테이너·원격 PC 실행(결정 70: 2차).
- 데스크톱 `wry` 자식 웹뷰(06-4 브라우저 2차).
- 07 실사용 데이터 수집·08 판정 모델 후보 목록·09 판정 모델 통합과 평가·10 종단 검증.

## 설계 요약

- `snap ui`는 `crates/snap-app` Tauri 앱을 실행하고, 앱 코어가 같은 프로세스 안에서 Axum 서버를 점화한 뒤 웹뷰 창을 연다(사이드카·별도 자식 서버 미사용, 결정 94).
- 프로젝트 경로는 `snap ui [경로]`(또는 `--project <경로>`) 인자와 앱 내 폴더 선택으로 받아 `ignite_server`에 넘긴다.
- `crates/snap-app/tauri.conf.json`의 `devUrl`·`beforeDevCommand`를 `ui/` Vite 설정(`55345`·`pnpm dev`)과 일치시킨다.
- 앱 종료 시 내장 서버와 하위 리소스를 회수해 고아 프로세스가 남지 않게 한다.
- 슬립 방지는 `GET/POST /settings`로 저장되는 옵트인 설정이고, 꺼져 있으면 아무것도 하지 않는다.
- 번들 크기·초기 로딩은 실측 결과를 문서에 남긴다(추정 금지).
- 전체 검증은 상위 `06-ui.md` `## AC`를 하나씩 대조하고, 안 열린 AC(예: 이후 별도 계획인 06-7·4단계)가 있으면 그 이유를 적는다.
- 금지: 06-1 분석 재실행, Take control, 기존 06-2 API 계약 파괴, 07~10 기능.

## 착수 전 점검 항목 표

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `harness/HARNESS.md` | 5절 6원칙 | 승인 전에는 문서만 쓴다 | 확인 (2026-12-22) | 해당 없음 |
| `docs/DECISIONS.md` | 결정 87(5) 슬립 방지·결정 107 | 옵트인 설정 `GET/POST /settings` 서버 저장 확장으로 영속화 | 확인 (2026-12-28) | 결정 87·107 |
| 결정 94 | Tauri 내장 Axum·번들 크기/초기 로딩 실측 | `snap-app`·`tauri.conf.json`(`55345`·`pnpm dev`)·작업 폴더 전달 정합 | 확인 (2026-12-28) | 결정 94 |
| `crates/snap-cli/src/main.rs`·`crates/snap-app/src/setup.rs` | 진입 자리·프로젝트 경로 고정 | `snap ui` 연결, `PathBuf::from(".")` 고정 해소, 종료 정리 | 확인 (2026-12-28) | - |
| `docs/plans/06-ui.md` 「AC」·「DoD」·「UI 재현」 절 | 상위 06 완료 조건(AC 1~7) | `06-ui.md` `## AC` 대조표 작성 | 확인 (2026-12-28) | - |

## 리스크

- 앱 종료 시 내장 서버 태스크나 PTY 자식이 회수되지 않으면 잔여 프로세스가 남는다. 종료 경로를 확인하고 남지 않는지 시험으로 본다.
- 웹뷰 로드 시점이 내장 서버 점화보다 빠르면 초기 요청이 실패한다. Tauri `setup`에서 점화 완료 후 상태를 등록하고 준비 대기를 확인한다.
- `tauri.conf.json` 포트·명령이 `ui/vite.config.ts`와 어긋나면 개발 실행이 실패한다. T1에서 정합을 맞춘다.
- 슬립 방지는 OS마다 방식이 다르다. Windows·WSL 양쪽에서 옵트인일 때만 걸리는지 확인한다.
- 상위 06 AC 중 별도 후속 계획(06-7·4단계)으로 이어지는 항목은 억지로 채우지 않고 이유와 후속 문서 위치를 적는다.

## 작업계획

| 단계 | 범위 | 금지 | 산출물 | 검증 명령 |
|---|---|---|---|---|
| T1 | `snap ui` 명령 + `snap-app` 내장 Axum 실행 + 작업 폴더 전달 + `tauri.conf.json` 정합(`55345`·`pnpm dev`) | 기존 06-2 API 계약 파괴(슬립 방지 `GET/POST /settings` 확장만 T3 허용) | `snap ui`·`snap-app` 동작 | `snap ui [경로]`로 Tauri 창 열림·개발 설정 일치 |
| T2 | 종료 정리(내장 서버·PTY 리소스 회수) | 고아 프로세스 남기기 | 종료 정리 | 종료 후 프로세스 없음 |
| T3 | 슬립 방지 옵트인(결정 87, `GET/POST /settings` 서버 저장 확장) | 기본으로 켜기 | 옵트인 설정 | 설정 영속화, 켤 때만 절전 차단 |
| T4 | 번들 크기·초기 로딩 실측(결정 94) | 추정 값 기록 | 실측 표 | 실측 수치 기록 |
| T5 | 전체 재현 시나리오 + [../../06-ui.md](../../06-ui.md) `## AC` 대조표 | AC 억지로 채우기 | 검증 보고서·AC 대조표 | 시나리오 전체 실행 |
| T-FIN | 구조 점검 | - | 구조 점검 표 | 작업 파일 전체 표 작성 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `crates/snap-cli/src/main.rs` | `snap ui` 명령 추가(Tauri 앱 실행·작업 폴더 인자 전달) | 계획 |
| `crates/snap-cli/src/ui_args.rs`·`ui_run.rs` | `snap ui` CLI 인자 파싱·Tauri 앱 실행 배선 | 계획 |
| `crates/snap-app/src/main.rs`·`crates/snap-app/src/setup.rs` | 내장 Axum 서버 점화, 작업 폴더 선택/인자 수신(`PathBuf::from(".")` 해소), 종료 정리, 슬립 방지 연동 | 계획 |
| `crates/snap-app/tauri.conf.json` | 개발 포트 `55345`·`beforeDevCommand` `pnpm dev` 정합 | 계획 |
| `crates/snap-core/src/server/` | 슬립 방지 옵트인 `GET/POST /settings` 서버 저장 확장 | 계획 |
| `docs/tasks/06/09-integration/T1-snap-ui.md` | 라운드 보고 | 계획 |
| `docs/tasks/06/09-integration/T2-cleanup.md` | 라운드 보고 | 계획 |
| `docs/tasks/06/09-integration/T3-sleep-guard.md` | 라운드 보고 | 계획 |
| `docs/tasks/06/09-integration/T4-bundle-measure.md` | 라운드 보고(실측 표) | 계획 |
| `docs/tasks/06/09-integration/T5-full-scenario.md` | 라운드 보고(`06-ui.md` `## AC` 대조표) | 계획 |
| `docs/tasks/06/09-integration/T-FIN-structure-check.md` | 구조 점검 표 | 계획 |

## DoD

- `snap ui` 한 명령으로 Tauri 내장 Axum 앱이 뜨고 작업 폴더가 서버에 전달된다.
- `crates/snap-app/tauri.conf.json`이 `ui/vite.config.ts`(`55345`·`pnpm dev`)와 일치한다.
- 종료 시 내장 서버와 하위 리소스(PTY 등)가 회수되고 고아 프로세스가 없다.
- 슬립 방지는 `GET/POST /settings` 옵트인일 때만 걸린다.
- 번들 크기·초기 로딩 실측이 문서에 있다(추정 없음).
- 상위 [../../06-ui.md](../../06-ui.md) `## AC` 대조표가 작성되고, 안 열린 AC는 이유가 적혀 있다.
- Rust 게이트 3종(Windows·WSL 각 1회) 및 프론트 게이트(`pnpm exec tsc --noEmit`, `pnpm lint`, 단위 테스트) 통과.
- 리뷰 PASS.
