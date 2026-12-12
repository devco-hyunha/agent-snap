# 04-3 서버 층 작업 계획

- 상태: 계획 (초안. 라우트·인증·TLS 설계는 착수 시 확정)
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review 11종): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).
- 점검 항목 표 정본 포인터: [plan.md](plan.md) `## 착수 전 점검 항목 표` 절. 이 문서에는 표를 다시 쓰지 않는다.

## 단계

(라우트·인증·TLS 설계는 04-3(서버 층) 착수 시 확정한다. 착수 시점에 단계 표를 채운다.)

## 잔여

(착수 후 작성.)

## 테스트 계획

가짜 승인자와 모의 서버를 주입하고 네트워크 없이 확인한다.

## DoD

- 상위 기획 AC 중 04-3 범위(서버 주소·포트 설정, 루프백 기본, 외부 접속 인증)를 충족한다.
- 게이트 3종 통과, Windows 로컬·WSL Ubuntu 게이트 3종을 같은 커밋에서 한 번씩 검증한다.
- `docs/reviews/04/`에 리뷰 PASS 기록이 있다.
- 구조 점검 표 산출물이 있고 위반 잔여를 이 절에 남겼다.
- 문서 연쇄 반영 목록 완료.