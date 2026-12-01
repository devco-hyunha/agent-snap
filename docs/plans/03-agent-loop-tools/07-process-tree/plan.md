# 03-7 프로세스 트리 종료: 상세 기획

- 상태: 계획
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

## 설계 근거

- MSDN Job Objects 실측: [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-7 프로세스 트리 종료 실측' 절.
- 결정 23: 명령 중단 시 트리 전체 종료. 결정 24: Job Object는 격리가 아니라 정리.
- PROJECT_RULES: OS 고유 코드는 OS별 파일로 분리.

## 작업계획

| 작업 | 범위 | 금지 | 산출물 | 검증 명령 | 선행 작업 |
|---|---|---|---|---|---|
| T1 프로세스 트리 종료 | Job Object·프로세스 그룹 조립, 손자 포함 종료 | breakaway 허용, 격리 | 트리 종료 모듈(OS별 파일) + 시험 | cargo fmt/clippy/test | 03-6 |
| T2 구조 점검 (미커밋 작업 파일 전수) | 03-7이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다 | 코드 변경·커밋·파일 삭제 | 구조 점검 표 산출물, 위반 잔여 이관 | 주석 전용 경량 게이트 | T1 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/tasks/03/07-process-tree/T1-process-tree.md` | 트리 종료 | 계획 |
| `docs/tasks/03/07-process-tree/T2-structure-check.md` | 미커밋 작업 파일 전수 구조 점검 | 계획 |

## AC

1. 명령 중단 시 자식·손자 프로세스가 테스트에서 남지 않음을 확인한다(플랫폼 가능 범위).
2. Windows는 breakaway 확장을 걸지 않아 이탈 경로가 막힘을 확인한다.
3. OS 고유 코드가 OS별 파일로 분리돼 `mod.rs`에 `#[cfg]` 본문 함수가 없다.
4. 게이트 3종 통과, 테스트 밖 `unwrap`/`expect`/`panic` 0건, 공개 항목에 한국어 문서 주석.

## DoD

AC 충족, 검증 통과(Windows 로컬·WSL Ubuntu 게이트 3종), 리뷰 PASS(`docs/reviews/03/`), Windows·Linux 동등 확인, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.
