# 03-6 작업 계획

- 상태: 계획 (착수 승인 대기)
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 run_command·승인자
- 근거: 연구 기록 '03-6 승인 화면 표시' 절.
- 범위: `run_command` 도구 본문, 승인자 기본 구현(L1), 실행·승인 deadline, 동작 단위 승인 표시, 상수·locale 배치.
- 금지: 프로세스 트리 종료(03-7), 백그라운드 전환·주기 확인(03-9), 콘솔(04), L2·L3.
- 확인: 미승인 미실행, 승인 만료 거부, 실행 만료 백그라운드 표시, 문구 배치.
- 검증: 게이트 3종.

### T2 구조 점검 (미커밋 작업 파일 전수)
- 범위: 03-6이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다. 대상 목록을 표 앞에 적고, 파일마다 나열한 항목·책임 묶음·책임 개수·위반 여부를 한 줄로 채운다. 100줄 초과 파일은 SRP 검토 판단 근거를 남긴다.
- 금지: 코드 변경, 커밋, 파일 삭제.
- 확인: 표에 대상 파일 전부를 담는다. 표에 없는 파일은 미점검으로 본다.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).
- 산출물: `docs/tasks/03/06-run-command/T2-structure-check.md`의 구조 점검 표

## 테스트 계획
가짜 승인자를 주입하고 네트워크 없이 확인한다. 실제 명령 실행이 필요한 시험은 짧은 표준 명령만 쓰고 임시 스크립트를 만들지 않는다.

## DoD
AC 1~6 충족, 게이트 3종 통과, Windows·Linux 동등 검증(Windows 로컬·WSL Ubuntu 게이트 3종), `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.