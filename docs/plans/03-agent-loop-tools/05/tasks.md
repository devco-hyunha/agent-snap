# 03-5 작업 계획

- 상태: 계획 (착수 승인 대기)
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 AGENTS.md 조립
- 범위: 루트 `AGENTS.md` 읽기 → 규범 뒤 원문 붙임, 상한 초과 길이 표시, 파일 없음·읽기 실패 구분 표시(locale 문구).
- 금지: 계층 우선순위, 하위 폴더 탐색, 색인·메모리, `CLAUDE.md` 병합.
- 확인: 원문 변형 없음, 앞머리 유지, 구분 표시 2종.
- 검증: 게이트 3종.

### T2 구조 점검 (미커밋 작업 파일 전수)
- 범위: 03-5가 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다.
- 금지: 코드 변경·커밋·파일 삭제.
- 확인: 대상 파일 전수 표, 위반 여부와 잔여 이관 목록.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).

## 테스트 계획
임시 폴더를 작업 폴더로 주입하고 네트워크 없이 확인한다.

## DoD
AC 1~4 충족, 게이트 3종 통과, Windows·Linux 동등 검증(Windows 로컬·WSL Ubuntu 게이트 3종), `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.