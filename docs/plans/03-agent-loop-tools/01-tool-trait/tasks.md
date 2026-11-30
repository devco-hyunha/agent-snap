# 03-1 작업 계획

- 상태: T1 완료 (r2 PASS 2026-11-29). T2 구조 점검 표 채움 완료·r1 미달 3건 보정 → r2 미달(major 1·minor 4) → 문서 정본 보정 완료 (점검 서브 bd9c1ff7, r1 리뷰 서브 f23d8385, r2 리뷰 서브 78b2ee86). r3 재리뷰는 HARNESS 9절로 닫음. 잔여 R1·R2는 T3 구현 완료·게이트 3종 Windows·WSL 통과, T3 독립 리뷰 r1 미달 minor 3건(모두 `.md` 상태 정합) → 문서 보정·코드 확정. 리뷰 기록 `docs/reviews/03/03-1-t1-r2.md`·`03-1-t2-r1.md`·`03-1-t2-r2.md`·`03-1-t3-r1.md`, 점검 기록 `docs/tasks/03/01-tool-trait/T2-structure-check.md`, 잔여 기록 `docs/tasks/03/01-tool-trait/T3-structure-fix.md`
- 하네스 전달: T-파일 `읽을 파일`에 `harness/HARNESS.md`, `AGENTS.md`, `harness/PROJECT_RULES.md`, dev-principles 색인(`.claude/skills/dev-principles/SKILL.md`)을 넣는다.
- 지정 잎(build·review): solid·dry·kiss-yagni·separation·naming·errors·security·testing·comments·workflow·constants-locale.
- 작업 방식: 세부 작업 하나는 한 번 위임하고 한 번 코드 리뷰로 끝낸다.
- 검증 명령: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`(게이트 3종).

## 단계

### T1 Tool 트레이트·결과 타입·컨텍스트·등록 목록 설계
- 범위: `Tool` 트레이트 시그니처, 도구 결과 타입, 도구 컨텍스트 타입, 등록 목록, `executes_writes` 칸, 승인자 인터페이스 선언.
- 금지: 도구 7종 본문 구현, 승인자 기본 구현, 호출 형식 왕복.
- 확인: 트레이트 구현 가짜 도구로 왕복 확인, 등록 목록 이름 조회, 승인자 인터페이스 분리.
- 검증: 게이트 3종.

### T2 구조 점검 (03-1 작업 파일 전수)
- 범위: 03-1 커밋 `09e48e2`의 코드 파일 21종을 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다. 03-1은 이미 병합됐고 구조 점검이 그 잔여라, PROJECT_RULES "미커밋 작업 파일"이 아니라 03-1이 만든 파일 전수를 대상으로 한다.
- 금지: 코드 변경·커밋·파일 삭제.
- 확인: 대상 파일 전수 표, 위반 여부와 잔여 이관 목록.
- 검증: 주석 전용 경량 게이트(`cargo fmt --check`).
- 결과: 위반 2건 → ① `src/tools/approval.rs`·`src/tools/approver.rs`의 접두 `approv` 되풀, ② `tests/tools/contract.rs`의 책임 혼합(`Tool` 트레이트 계약 시험에 `ToolContext` 필드 확인 섞음). 잔여는 같은 계획 잔여로 이관(아래 `## 잔여` 절).

## 잔여 (T2 구조 점검 이관분)

- 상태: 완료 (R1·R2 구현 완료·게이트 3종 Windows·WSL 통과. T3 상세 문서는 `docs/tasks/03/01-tool-trait/T3-structure-fix.md`. 독립 리뷰 r1 미달 minor 3건 → 문서 보정·코드 확정. 커밋 `1371b0c` → PR #19로 `feature/agent` 병합)

| 번호 | 대상 | 위반 사유 | 할 일 |
|---|---|---|---|
| R1 | `crates/snap-core/src/tools/approval.rs`·`crates/snap-core/src/tools/approver.rs` | 같은 폴더에 접두 `approv` 되풀 2종 | 승인 관련 파일 두 종을 `src/tools/approval/`로 묶고 파일 이름에서 접두를 뺀다. `src/tools/mod.rs`의 `mod` 선언·재수출 줄과 참조 경로를 함께 고친다 |
| R2 | `crates/snap-core/tests/tools/contract.rs` | `Tool` 트레이트 계약 시험에 `ToolContext` 필드 확인(`context.working_dir`)을 섞어 서로 다른 요구를 몰아넣음 | `ToolContext` 필드 확인을 컨텍스트 주입 시험 파일로 옮기고, `fake_tool_reports_name_description_schema`에는 이름·설명·스키마 확인만 남긴다 |

## 테스트 계획
네트워크 없이 가짜 도구·가짜 승인자로 확인한다. 임시 폴더를 작업 폴더로 주입한다.

## DoD
AC 1~5 충족, 게이트 3종 통과(Windows 로컬·WSL Ubuntu), `docs/reviews/03/`에 리뷰 PASS 기록, 문서 연쇄 반영 목록 완료, 구조 점검 표 산출물·위반 잔여 같은 계획 이관(R1·R2).