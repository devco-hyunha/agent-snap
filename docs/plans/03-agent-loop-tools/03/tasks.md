# 03-3 작업 계획

- 상태: 계획 (착수 승인 대기)
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 읽기·쓰기·편집 도구
- 범위: `read_file`·`write_file`·`edit_file`(검색-치환, 다중 일치 실패), 읽기 상한과 구간 읽기.
- 금지: `run_command`, 경로 경계(경계는 T3가 담당).
- 확인: 다중 일치 실패, 큰 파일 거부, `offset`·`limit` 동작.
- 검증: 게이트 3종.

### T2 목록·검색 도구
- 근거: 연구 기록 '03-3 ripgrep 성능과 `.gitignore` 기본 존중' 절.
- 범위: `list_dir`·`glob`·`grep`, 고정 제외(`.git`·`target`).
- 금지: `.gitignore` 규칙 해석.
- 확인: 패턴 일치, 고정 제외.
- 검증: 게이트 3종.

### T3 경로 경계·비밀 차단
- 범위: 작업 폴더 밖 거부(`..`·절대 경로·심볼릭 링크), `snap.jsonc`·`credentials.jsonc` 차단.
- 금지: `.env` 계열(별도 T4), 규칙 일반화.
- 확인: 경계 거부 3종, 차단 읽기·쓰기·목록·검색.
- 검증: 게이트 3종.

### T4 `.env` 계열 차단
- 범위: `.env`·`.env`로 시작하는 파일 읽기·쓰기·목록·검색 차단.
- 금지: 일반 패턴 규칙 확장.
- 확인: 차단 4경로 확인.
- 검증: 게이트 3종.

### T5 구조 점검 (미커밋 작업 파일 전수)
- 범위: 03-3이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다. 대상 목록을 표 앞에 적고, 파일마다 나열한 항목·책임 묶음·책임 개수·위반 여부를 한 줄로 채운다. 100줄 초과 파일은 SRP 검토 판단 근거를 남긴다.
- 금지: 코드 변경, 커밋, 파일 삭제.
- 확인: 표에 대상 파일 전부를 담는다. 표에 없는 파일은 미점검으로 본다.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).
- 산출물: `docs/tasks/03/03-file-tools/T5-structure-check.md`의 구조 점검 표

## 테스트 계획
임시 폴더를 작업 폴더로 주입하고 네트워크 없이 확인한다. 사용자 설정 폴더 경로는 02의 `config_dir_in` 주입을 재사용한다.

## DoD
AC 1~5 충족, 게이트 3종 통과, Windows·Linux 동등 검증(Windows 로컬·WSL Ubuntu 게이트 3종), `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.