# 03-7 작업 계획

- 상태: 계획 (착수 승인 대기)
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 프로세스 트리 종료
- 범위: Job Object 조립(Windows), 프로세스 그룹 시그널(Linux), 손자 포함 종료, OS별 파일 분리.
- 금지: breakaway 허용, 실행 격리, `mod.rs`에 `#[cfg]` 본문.
- 확인: 중단 후 잔여 프로세스 없음, breakaway 미설정, 파일 분리.
- 검증: 게이트 3종.

### T2 구조 점검 (미커밋 작업 파일 전수)
- 범위: 03-7이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다.
- 금지: 코드 변경·커밋·파일 삭제.
- 확인: 대상 파일 전수 표, 위반 여부와 잔여 이관 목록.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).

## 테스트 계획
짧은 표준 명령으로 자식·손자를 만들고, 중단 후 잔여를 확인한다. 임시 스크립트는 만들지 않는다.

## DoD
AC 1~4 충족, 게이트 3종 통과, Windows·Linux 동등 검증(Windows 로컬·WSL Ubuntu 게이트 3종), `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.