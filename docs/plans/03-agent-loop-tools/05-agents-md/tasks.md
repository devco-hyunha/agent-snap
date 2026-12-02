# 03-5 작업 계획

- 상태: 완료 (T1·T2·T3 리뷰 PASS, 작업 단위 종합 리뷰 r1 minor 3건 문서 정정 해소·PASS. PR #23으로 `feature/agent` 병합 완료(2026-12-02))
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 AGENTS.md 조립
- 범위: 루트 `AGENTS.md` 읽기, 규범 뒤 원문 붙임, 상한 초과 길이 표시, 파일 없음·읽기 실패 구분 표시(locale 문구).
- 금지: 계층 우선순위, 하위 폴더 탐색, 색인·메모리, `CLAUDE.md` 병합.
- 확인: 원문 변형 없음, 앞머리 유지, 구분 표시 2종.
- 검증: 게이트 3종.

### T2 구조 점검 (미커밋 작업 파일 전수)
- 범위: 03-5가 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다. 대상 목록을 표 앞에 적고, 파일마다 나열한 항목·책임 묶음·책임 개수·위반 여부를 한 줄로 채운다. 100줄 초과 파일은 SRP 검토 판단 근거를 남긴다.
- 금지: 코드 변경, 커밋, 파일 삭제.
- 확인: 표에 대상 파일 전부를 담는다. 표에 없는 파일은 미점검으로 본다.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).
- 산출물: `docs/tasks/03/05-agents-md/T2-structure-check.md`의 구조 점검 표

### T3 잔여 R1·R2 보정 (접두 되풀 자리 옮김)
- 범위: `project` 접두를 되풀한 파일 둘을 `src/agent/project/` 아래 `read.rs`·`types.rs`로 옮기고 `mod.rs` 골격(선언·재수출만)을 만든다. 이동 뒤 참조(주석·독스트링·문서)를 함께 고친다. `notice_text`를 별도 파일로 뗄지 판단한다.
- 금지: 동작·공개 API 시그니처 변경, 시험 단정·통과 개수 변경, 커밋·푸시·병합, 파일 삭제.
- 확인: `agent` 폴더에 `project` 접두 파일이 없고, 옮긴 자리를 가리키는 문서에 옛 경로가 남지 않는다. R2 판단 근거가 라운드 보고에 있다.
- 검증: 게이트 3종 (Windows·WSL Ubuntu).
- 산출물: `docs/tasks/03/05-agents-md/T3-prefix-move.md`의 라운드 보고

## 테스트 계획
임시 폴더를 작업 폴더로 주입하고 네트워크 없이 확인한다.

## DoD
AC 1~4 충족, 게이트 3종 통과, `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료. Windows·Linux 동등 확인.

## 잔여

- R1 자리 옮김 (T2 구조 점검 이관, minor): `crates/snap-core/src/agent/project.rs`·`crates/snap-core/src/agent/project_types.rs`가 한 폴더에서 `project` 접두를 되풀한다. PROJECT_RULES의 접두 규칙(같은 접두 파일은 하위 폴더로 묶고 파일 이름에 접두를 되풀하지 않는다)에 걸림. `src/agent/project/` 아래 `read.rs`·`types.rs`로 옮기고 `mod.rs` 골격으로 나눈다. 이동 뒤 참조 설명(주석·독스트링·문서 참조)도 함께 고친다. → T3에서 이동 완료 (`docs/tasks/03/05-agents-md/T3-prefix-move.md`)
- R2 표시 집계 판단 (T2 구조 점검 이관, minor): `crates/snap-core/src/agent/project_types.rs`의 `notice_text`가 `notice`·`rules_text`·`over_limit_notice`를 조합하는 추가 책임으로 읽힘. R1 이동과 함께 별도 파일로 뗄지 판단하고, 그대로 두면 그 판단 근거를 라운드 보고에 남긴다. → T3에서 `types.rs`에 그대로 둠으로 판단 (근거: T3 라운드 보고)
