# 03-7 작업 계획

- 상태: 완료 (착수 승인 2026-12-03. T1 r1~r5 닫음, T2 구조 점검 완료, 작업 단위 종합 리뷰 PASS, 잔여 R1~R3 r6 해소, 게이트 4종 Windows·WSL 통과. `feature/agent` 병합 완료 (2026-12-04))
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 프로세스 트리 종료
- 범위: Job Object 조립(Windows), 프로세스 그룹 시그널(Linux), 손자 포함 종료, OS별 파일 분리.
- 금지: breakaway 허용, 실행 격리, `mod.rs`에 `#[cfg]` 본문.
- 확인: 중단 후 잔여 프로세스 없음, breakaway 미설정, 파일 분리, 트리 종료 호출 결과 검사.
- 검증: 게이트 3종.
- 상태: 완료 (r1~r5 닫음. 리뷰 기록 `docs/reviews/03/03-7-t1-r1·r2·r4·r5.md`)

### T2 구조 점검 (미커밋 작업 파일 전수)
- 범위: 03-7이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다.
- 금지: 코드 변경·커밋·파일 삭제.
- 확인: 대상 파일 전수 표, 위반 여부와 잔여 이관 목록.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).
- 상태: 완료 (표 산출 `docs/reviews/03/03-7-t2-structure.md`. 위반 0. 잔여 R1은 r5에서 분리 해소, R2·R3은 유지 기록)

## 잔여

- Linux 프로그램 종료 정리(`PR_SET_PDEATHSIG` 포함): 03-7은 드롭에서 그룹 시그널을 보내지 않는다(결정 46). 셸을 거둔 뒤에는 pid가 다른 프로세스에 재사용될 수 있어 드롭 시그널은 남의 프로세스를 죽일 수 있다. `PR_SET_PDEATHSIG`는 "자식을 만든 스레드" 종료에 묶여 워커 스레드 재활용 시 조기 종료 위험이 있다. 근거: `docs/research/03-agent-loop-tools.md` '03-7 Linux 종료 경로 조사' 절, `docs/reviews/03/03-7-t2-structure.md`. → 03-9 백그라운드 전환 기획에서 함께 설계했다: 전용 감시 스레드 + `PR_SET_PDEATHSIG`(결정 50, 2026-12-06). 03-9 `plan.md`의 `## 근거(선행 계획 잔여)` 절이 이 항목을 받는다.
- 03-7 T2 구조 점검의 유지 기록 2건: `crates/snap-core/src/tools/spawn/report.rs`의 데이터 타입 3종 동거(`PipedStreams`·`RunReport`·`WaitOutcome`)와 `crates/snap-core/src/tools/spawn/job.rs` 111줄(100줄 트리거). 책임 하나로 판단해 유지했고, 같은 파일을 다시 고칠 때 책임을 먼저 검토한다. 근거: `docs/reviews/03/03-7-t2-structure.md` 잔여 R2·R3.

## 테스트 계획
짧은 표준 명령으로 자식·손자를 만들고, 중단 후 잔여를 확인한다. 임시 스크립트는 만들지 않는다.

## DoD
AC 1~4 충족, 게이트 3종 통과, Windows·Linux 동등 검증(Windows 로컬·WSL Ubuntu 게이트 3종), `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.