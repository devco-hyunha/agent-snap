# 03-9 작업 계획

- 상태: 계획 (착수 승인 대기)
- 선행 계획 잔여: 03-7 `tasks.md`의 `## 잔여` 절을 받는다. Linux 프로그램 종료 정리(`PR_SET_PDEATHSIG` 포함)와 스폰 정지·재개 확장 여부를 이 계획 T1·T2에서 함께 설계한다. 상세는 03-9 `plan.md`의 `## 근거(선행 계획 잔여)` 절.
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 백그라운드 전환 규칙
- 범위: 전환 조건 3종(600초 초과 예측·백그라운드 명시·사용자 지시), 전환 시 결과 표시. 백그라운드로 살려두는 자식의 부모 종료 정리를 함께 설계한다(03-7 잔여, 결정 46).
- 금지: 자동 전환.
- 확인: 조건 3종만 전환, 자동 전환 금지. Linux 프로그램 종료 정리 경로 확인(결정 46 근거 조사).
- 검증: 게이트 3종.

### T2 주기 점검·wake
- 범위: 점검 시각 계산·등록, 점검 시 출력·종료 확인, 종료 + 완결 / 미종료 + 증가 판단, 종료 wake.
- 금지: wake를 쓰지 않는 순수 폴링.
- 확인: 점검 등록, 판단 2경로, wake 즉시 발생.
- 검증: 게이트 3종.

### T3 구조 점검 (미커밋 작업 파일 전수)
- 범위: 03-9가 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다.
- 금지: 코드 변경·커밋·파일 삭제.
- 확인: 대상 파일 전수 표, 위반 여부와 잔여 이관 목록.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).

## 테스트 계획
가짜 시간·가짜 출력으로 네트워크 없이 확인한다. 실제 오래 도는 명령을 쓰지 않는다.

## DoD
AC 1~7 충족, 게이트 3종 통과, Windows·Linux 동등 검증(Windows 로컬·WSL Ubuntu 게이트 3종), `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.