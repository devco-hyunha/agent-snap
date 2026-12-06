# 03-7 프로세스 트리 종료: 상세 기획

- 상태: 완료 (착수 승인 2026-12-03. T1 r1~r5 닫음, T2 구조 점검 표 산출, 잔여 R1은 r5에서 분리 해소. 03-boundary-read-fix에서 이관한 잔여 R1~R3은 r6에서 해소. 작업 단위 종합 리뷰 PASS(`docs/reviews/03/03-7-unit-r1.md`)·잔여 리뷰 r6 PASS(`docs/reviews/03/03-7-residual-r6.md`), 게이트 4종 Windows·WSL 통과. `feature/agent` 병합 완료 (2026-12-04). Linux 프로그램 종료 정리는 잔여 4로 03-9 이관)
- 상위 문서: [../../03-agent-loop-tools.md](../../03-agent-loop-tools.md), 선행: [03-6](../06-run-command/plan.md)

## 목적

명령 중단·프로그램 종료 시 셸과 그 하위 프로세스 트리를 플랫폼별로 종료한다.

## 범위(In)

- Windows: Job Object(`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`)로 셸을 묶어 트리 전체 종료. 셸보다 먼저 Job Object를 만든다.
- Linux: 프로세스 그룹 시그널로 종료.
- breakaway 확장(`JOB_OBJECT_LIMIT_BREAKAWAY_OK`·`JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK`)은 걸지 않아 Windows에서는 이탈 경로를 막는다.
- OS별 파일 분리(mod·unix·windows)로 OS 고유 코드를 한복판에 섞지 않는다.

## 비범위(Out)

- 실행 격리(AppContainer 등): 결정 24 보류. Job Object는 「자식 정리」로만 쓴다.
- 백그라운드 전환: 03-9.
- Unix `setsid`로 새 세션을 만든 자식의 그룹 시그널 범위 밖: 시험으로 범위 밖 표시.

## 리서치 및 설계 근거

- MSDN Job Objects 실측: [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-7 프로세스 트리 종료 실측' 절.
- 결정 23: 명령 중단 시 트리 전체 종료. 결정 24: Job Object는 격리가 아니라 정리.
- PROJECT_RULES: OS 고유 코드는 OS별 파일로 분리.
- 저수준 크레이트 선택 조사(2026-12-03, crates.io API로 직접 확인): `windows-sys` 0.101.0(Job Object 날호출, 의존 1개 `windows-link`·패키지 2.52MB, MSRV 1.85) + `libc` 0.2.191(Linux 그룹 시그널) 채택. `windows` 0.101.0(의존 6개·패키지 9.48MB)·`nix`·`libc` 단독+FFI는 기각. Codex CLI는 `winapi`로 날호출 직접 조립하고, Zed·Amazon Q·Aider는 Job Object를 쓰지 않는다. Codex에는 breakaway를 걸지 않는 경로(`create_without_breakaway`)가 있어 snap 설계와 같은 플래그다. 안전 래퍼를 쓰는 에이전트는 사실상 없다. 결정 44. 상세: [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-7 저수준 크레이트 비교' 절.

## 착수 전 점검 항목 표

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `docs/research/03-agent-loop-tools.md` '03-7 프로세스 트리 종료 실측' 절 | Job Object에 셸 할당 시 손자까지 함께 종료, breakaway 확장 미걸림으로 Windows 이탈 경로 차단, 셸보다 Job Object를 먼저 생성 | Windows는 `CreateJobObjectW`+`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` 경로로 고정. Linux는 그룹 시그널. `setsid` 자식은 범위 밖 표시 | 확인함 (2026-12-03 사용자 승인) | 23·24 |
| `docs/RESEARCH.md` 03 행 | Prospero 벤치마크(트리 정리·timeout 후 wake), MSDN Job Objects 실측 행 | 트리 종료는 03-7, 백그라운드 전환은 03-9로 분리. 03-7은 트리 정리만 | 확인함 (2026-12-03) | 23 |
| `docs/DECISIONS.md` 23·24 | 명령 중단 시 트리 전체 종료(Windows Job Object), Job Object는 격리 아닌 정리 | 실행 격리(AppContainer 등)는 결정 24 보류로 두지 않음. 03-7 범위 확인 | 확인함 (2026-12-03) | 23·24 |
| `harness/HARNESS.md`·`harness/PROJECT_RULES.md` | 승인·안전 6원칙, OS별 파일 분리(`mod.rs`에 `#[cfg]` 본문 금지), 구조 점검 규칙, 잔여 PASS 뒤 다음 계획 착수 | 잔여 3건(03-boundary-read-fix)을 03-7 안에서 잇기로 사용자 결정. OS별 파일 분리는 `tools/spawn/{mod,windows,unix}.rs` 관례 재사용 | 확인함 (2026-12-03) | 42·43 |
| `docs/plans/03-agent-loop-tools.md` 순서 표 | 03-7 선행 03-6, 다음 03-8·03-9 | 03-6 완료(PR #24). 03-7이 순서 7. 03-9는 03-7 선행 | 확인함 (2026-12-03) | 23·24 |
| `docs/plans/03-agent-loop-tools/06-run-command/` | 03-6 `run_command`·승인자·deadline 구현 완료 | 종료 트리거가 03-6의 `run_command` 결과 상태(중단)·deadline 만료와 연결. `spawn/wait.rs`의 `child.kill()` 단일 kill 경로가 트리 종료로 확장됨 | 확인함 (2026-12-03) | 23 |
| `crates/snap-core/src/tools/spawn/` | 기존 셸 스폰 골격(`spawn_command`가 `Child` 반환), OS별 파일 분리 관례, 호출부는 `tools/run_command/mod.rs` 2곳 | Job Object 핸들이 스폰 결과와 같은 수명을 갖게 `Spawned` 묶음으로 바꾼다(결정 45). 할당은 스폰 직후, 정지·재개는 03-9 이관. Linux는 `process_group` 설정 | 확인함 (2026-12-03) | 23·45 |
| `crates/snap-core/Cargo.toml`·루트 `Cargo.toml` | 의존성에 `windows`·`libc`·`nix` 없음, 워크스페이스 린트에 `unsafe_code = "forbid"` | 저수준 크레이트는 `windows-sys`+`libc`로 확정(결정 44). `unsafe`는 Job Object 핸들 소유 파일·Linux 시그널 파일에서만 모듈 단위로 풀어 좁게 허용 | 확인함 (2026-12-03) | 44 |
| `docs/INDEX.md`·`docs/PLAN.md` | `INDEX.md`는 문서 골격 설명만 두고 계획별 항목을 나열하지 않는 구조. `PLAN.md` 03 행에 03-7 착수 기록 반영 완료 | `INDEX.md`는 구조 문서라 추가 항목 불필요. `PLAN.md` 03 행 연결로 갈음 | 확인함 (2026-12-03) | 42·43 |

## 작업계획

| 작업 | 범위 | 금지 | 산출물 | 검증 명령 | 선행 작업 |
|---|---|---|---|---|---|
| T1 프로세스 트리 종료 | Job Object·프로세스 그룹 조립, 손자 포함 종료 | breakaway 허용, 격리 | 트리 종료 모듈(OS별 파일) + 시험 | cargo fmt/clippy/test | 03-6 |
| T2 구조 점검 (미커밋 작업 파일 전수) | 03-7이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다 | 코드 변경·커밋·파일 삭제 | 구조 점검 표 산출물, 위반 잔여 이관 | 주석 전용 경량 게이트 | T1 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/tasks/03/07-process-tree/T1-process-tree.md` | 트리 종료 (r5 잔여 R1 보정까지 담음) | 완료 (r1~r5 닫음, 작업 단위 종합 리뷰 PASS 2026-12-04, `feature/agent` 병합 완료 2026-12-04) |
| `docs/reviews/03/03-7-t2-structure.md` | 미커밋 작업 파일 전수 구조 점검 (표 산출물) | 완료 (잔여 R1은 r5에서 해소, R2·R3은 기록만) |

## AC

1. 명령 중단 시 자식·손자 프로세스가 테스트에서 남지 않음을 확인한다(플랫폼 가능 범위).
2. Windows는 breakaway 확장을 걸지 않아 이탈 경로가 막힘을 확인한다.
3. OS 고유 코드가 OS별 파일로 분리돼 `mod.rs`에 `#[cfg]` 본문 함수가 없다.
4. 프로그램이 끝날 때 Job Object가 닫혀 트리가 정리됨을 확인한다(핸들 드롭·프로세스 종료 경로). Linux의 프로그램 종료 정리는 범위 밖(잔여 4).
5. 게이트 3종 통과, 테스트 밖 `unwrap`/`expect`/`panic` 0건, 공개 항목에 한국어 문서 주석.
6. `unsafe`는 Job Object 핸들 소유 파일과 Linux 시그널 파일에서만 모듈 단위로 허용하고, 그 밖의 코드에는 `unsafe_code = "forbid"`를 유지함을 확인한다(결정 44).

## 잔여 (03-boundary-read-fix에서 이관)

| 번호 | 잔여 | 근거 | 처리 시점 |
|---|---|---|---|
| 1 | Windows 675 / WSL 674 시험 수 차이: `tests/key_ops/permissions/reject.rs`의 `#[cfg(windows)]` 전용 시험 1종이 유닉스 빌드에서 빠짐. OS별 실경로 시험을 양쪽에 함께 두기 | `docs/reviews/03/03-boundary-t12-r4-r1.md` | 해소 (r6): `tests/key_ops/permissions/new/unix.rs`에 같은 책임(새 자격 쓰기 실패 시 자격 파일 잔여 없음) 확인 시험 `new_credentials_write_failure_leaves_no_file` 추가. Windows 680 / WSL 681 |
| 2 | `config/save/endpoint/linked.rs`의 `prepare_config` 읽기 클레임이 `config/save/validated.rs`의 `read_config_text`와 중복 (레거시) | `docs/reviews/03/03-boundary-t12-r2-r1.md` | 해소 (r6): `validated.rs`의 `read_config_text`를 `pub(crate)`로 열어 읽기 정본 한곳으로 만들고, `linked.rs`의 자체 `read_to_string` 클레임을 제거 |
| 3 | 시험 재료 상수 `TWO_KEYS` 중복: `tests/key_ops/update.rs`·`remove.rs`가 자체 정의 (정본은 `key_ops/materials.rs`) | `docs/reviews/03/03-boundary-t12-r8-r1.md` | 해소 (r6): `update.rs`·`remove.rs`의 자체 정의를 지우고 `crate::materials::TWO_KEYS` 재사용 |
| 4 | Linux 프로그램 종료 정리(`PR_SET_PDEATHSIG` 포함): 신호가 "자식을 만든 스레드" 종료에 묶여 워커 스레드 재활용 시 조기 종료 위험이 있다. 03-9 백그라운드 기획과 함께 설계한다 | `docs/research/03-agent-loop-tools.md` '03-7 Linux 종료 경로 조사' 절 (2026-12-03 사용자 결정) | 해소 (2026-12-06): 03-9에서 전용 감시 스레드 + `PR_SET_PDEATHSIG`로 설계 확정(결정 50) |

## DoD

AC 충족, 검증 통과(Windows 로컬·WSL Ubuntu 게이트 3종), 리뷰 PASS(`docs/reviews/03/`), Windows·Linux 동등 확인, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.
