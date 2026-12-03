# 03-6 run_command·승인자 주입·승인/실행 deadline: 상세 기획

- 상태: 완료 (T1 r5 PASS, T2 구조 점검 완료, T3 잔여 2건 해소, 작업 단위 전체 리뷰 PASS. PR #24로 `feature/agent` 병합 완료 2026-12-02. 경계·stdin 보정은 유지보수 `03-boundary-read-fix` T2·단위 PASS·T11 PASS·`feature/agent` 병합 완료(2026-12-02))
- 상위 문서: [../../03-agent-loop-tools.md](../../03-agent-loop-tools.md), 선행: [03-2](../02-agent-loop/plan.md), [03-3](../03-file-tools/plan.md)

## 목적

`run_command` 도구를 만들고, CLI가 주입하는 승인자 인터페이스로 명령 실행 전 확인을 붙이며, 실행·승인 시간 상한을 적용한다.

## 범위(In)

- `run_command` 도구: 표준 출력·표준 오류(잘림 표시 가능), 종료 코드, 상태(완료·거부·중단) 반환.
- 작업 디렉터리 경계: `working_dir`을 03-3 `guarded_root`로 검사한다. 경계 밖이면 미실행. 유지보수 `03-boundary-read-fix` T2.
- 자식 표준 입력은 닫는다(결정 40). 도구 인자에 stdin 칸을 두지 않는다.
- 승인자 주입: 결정 23의 CommandApprover 기본 구현(L1: 매 `run_command` 전 확인). 승인자 미주입·비대화형은 기다리지 않고 즉시 거부.
- 승인 응답 값 5종(`Approved`·`Rejected`·`Expired`·`Missing`·`Cancelled`)과 호출 단위 표식 소비, 비동기 승인 대기(`tokio::select!`)를 둔다.
- 실행 deadline: `agent.run_command_deadline` 기본 600초. 만료 시 03-9의 백그라운드 전환을 알린다.
- 승인 deadline: `agent.approval_deadline` 기본 300초. 기한까지 응답 없으면 거부.
- 승인 요청은 도구 이름이 아니라 동작 단위(명령 실행·파일 수정·도구 호출)로 쪼개서 밝힌다.
- 상수·문구 자리: deadline 기본값은 상수 모듈, 화면·거부·승인 문구는 locale 모듈.
- 설정 `agent` 섹션: `Config`에 `agent` 섹션을 새로 두고 `run_command_deadline`·`approval_deadline`를 초 단위로 읽는다. 02 설정 읽기 규칙(기본값·검증)을 따른다.

## 비범위(Out)

- 프로세스 트리 종료: 03-7.
- 백그라운드 전환·주기 확인: 03-9.
- 콘솔(사람 확인 창): 04 배치.
- L2·L3 자동화 단계: 06 이후(결정 23).

## 설계 근거

- Prospero deadline·권한 미응답 거부: [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-6 Prospero 코딩 하네스 벤치마크' 절.
- opencode·Codex 승인 정책: 같은 파일 '03-1 도구 인터페이스와 작은 모델 논문' 절의 '에이전트 도구 설계 참고' 항목.
- 결정 23: 실행 600초·승인 300초, L1 기본, 승인자 미주입 즉시 거부.
- 승인 화면 표시(선택지 4지, 표시 항목 3종, 도구 저장 패턴 제안): [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-6 승인 화면 표시' 절.
- 승인 응답 5종(`ApprovalReply`), 비동기 승인 대기(`tokio::select!`), 승인 표식 호출 단위 소비 규칙. 선택지 4지 영속 저장은 04 콘솔 배치로 두고 03-6 범위 밖.

## 작업계획

| 작업 | 범위 | 금지 | 산출물 | 검증 명령 | 선행 작업 |
|---|---|---|---|---|---|
| T1 run_command·승인자 | 도구 본문, 승인자 기본 구현, 실행·승인 deadline, 동작 단위 승인 표시 | 트리 종료, 백그라운드 | 도구·승인자 모듈 + 상수·locale + 시험 | cargo fmt/clippy/test | 03-2·03-3 |
| T2 구조 점검 (미커밋 작업 파일 전수) | 03-6이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다 | 코드 변경·커밋·파일 삭제 | 구조 점검 표 산출물, 위반 잔여 이관 | 주석 전용 경량 게이트 | T1 |
| T3 잔여 2건 보정 | 승인 판별·조립 4함수를 `tools/approval/call.rs`로 옮기고 시험 재료를 승인자·설정 재료로 나눈다 | 동작·공개 API 시그니처 변경, 시험 단정·통과 개수 변경, 커밋·푸시·병합 | 이동·분리 반영, 라운드 보고 | 게이트 3종 (Windows·WSL) | T2 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/tasks/03/06-run-command/T1-run-command.md` | run_command·승인자 | 완료 (r5 PASS, `docs/reviews/03/03-6-t1-r1-r5.md`) |
| `docs/tasks/03/06-run-command/T2-structure-check.md` | 미커밋 작업 파일 전수 구조 점검 | 완료 (표 54종 + T3 신규 5종, 위반 2건 해소) |
| `docs/tasks/03/06-run-command/T3-residual-fix.md` | 잔여 2건 보정(승인 판별 분리·시험 재료 분리) | 완료 (이동·분리 반영, r1 minor 2건 해소, `docs/reviews/03/03-6-t3-r1.md`) |

## AC

1. run_command 미승인 시 명령이 실행되지 않음을 테스트로 확인한다(AC 2 계승).
2. 승인 응답 deadline 만료 시 명령이 실행되지 않고 거부로 기록됨을 테스트로 확인한다(AC 9 계승).
3. 승인자 미주입·비대화형은 즉시 거부한다.
4. 실행 deadline 만료는 03-9의 백그라운드 전환 표시로 이어진다.
5. 승인 요청 문구가 동작 단위로 밝혀짐을 테스트로 확인한다.
6. 승인 표식을 받은 호출 하나만 실행되고 같은 판의 다음 호출은 다시 승인자를 탐을 테스트로 확인한다.
7. `Config`의 `agent` 섹션이 `run_command_deadline`·`approval_deadline`를 초 단위로 읽고 기본값(600초·300초)을 갖춤을 테스트로 확인한다.
8. 비밀 파일(`.env` 계열)을 읽으려는 명령도 다른 명령과 똑같이 L1 승인자를 탄다. 승인 없이는 실행되지 않음을 테스트로 확인한다.
9. `working_dir`이 작업 폴더 밖이면 명령이 실행되지 않고 경계 밖 사유로 거부됨을 테스트로 확인한다(유지보수 T2).
10. 자식 표준 입력이 닫혀 입력을 요구하는 명령이 대기하지 않고 끝남을 테스트로 확인한다(결정 40).
11. 게이트 3종 통과, 테스트 밖 `unwrap`/`expect`/`panic` 0건, 공개 항목에 한국어 문서 주석.

## 리스크

- `run_command`로 비밀 파일을 읽는 우회는 이름 규칙으로 다 막을 수 없다. 실행 전 사용자 확인으로 막고 스모크 보고에 한계로 적는다.
- 승인 timeout과 무인 계속을 혼동하지 않는다. 만료=거부는 자동화 단계가 아니다(결정 23).

## DoD

AC 충족, 검증 통과(Windows 로컬·WSL Ubuntu 게이트 3종), 리뷰 PASS(`docs/reviews/03/`), 구조 점검 표 산출물·위반 잔여 같은 계획 이관.
