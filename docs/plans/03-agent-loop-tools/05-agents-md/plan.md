# 03-5 AGENTS.md 읽기 조립: 상세 기획

- 상태: 완료 (T1·T2·T3 리뷰 PASS, 작업 단위 종합 리뷰 r1 minor 3건 문서 정정 해소·PASS. PR #23으로 `feature/agent` 병합 완료(2026-12-02). 잔여 R1 제품 연결은 04-1 이관)
- 상위 문서: [../../03-agent-loop-tools.md](../../03-agent-loop-tools.md), 선행: [03-2](../02-agent-loop/plan.md)

## 목적

작업 폴더의 `AGENTS.md`를 읽어 프로젝트 지시를 시스템 프롬프트에 조립한다. 03은 04 규칙 계층 설계에 앞서 최소 형태만 쓴다.

## 범위(In)

- 루트 `AGENTS.md` 단일 파일만 읽기.
- 조립 순서: 규범(시스템 프롬프트) 뒤에 AGENTS.md 원문을 붙임. 컨텍스트 앞머리 유지.
- 상한 초과 시 길이 표시만(Codex와 잘 달리 잘라 넣지 않음).
- 읽기 실패는 요청 기록(시스템 메시지)에 표시하고 파일 없음과 구분한다. 화면 창구 표시는 03 비범위(대화형 화면)이고 04에서 다룬다.

## 비범위(Out)

- 가장 가까운 AGENTS.md가 앞 지침을 덮어쓰는 계층 우선순위: 04 배치.
- 규칙 파일 색인·메모리: 04 배치.
- CLAUDE.md 병합 읽기: 미적용(AGENTS.md 우선 관례).

## 설계 근거

- Codex AGENTS.md·Claude Code memory·Cursor rules·OpenCode rules: [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-5 AGENTS.md 규칙 파일 주입' 절.
- Lost in the Middle(arXiv 2307.03172): 컨텍스트 앞머리 유지 근거.

## 작업계획

| 작업 | 범위 | 금지 | 산출물 | 검증 명령 | 선행 작업 |
|---|---|---|---|---|---|
| T1 AGENTS.md 조립 | 읽기 → 규범 뒤 원문 붙임, 상한 표시, 읽기 실패 표시 | 계층 우선순위, 색인 | 조립 모듈 + 시험 | cargo fmt/clippy/test | 03-2 |
| T2 구조 점검 (미커밋 작업 파일 전수) | 03-5가 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다 | 코드 변경·커밋·파일 삭제 | 구조 점검 표 산출물, 위반 잔여 이관 | 주석 전용 경량 게이트 | T1 |
| T3 잔여 R1·R2 보정 | `project` 접두 되풀 파일을 `src/agent/project/` 아래로 옮기고 `notice_text` 분리 판단 | 동작·공개 API 시그니처 변경, 시험 단정 변경, 파일 삭제 | 옮긴 파일 3종과 참조 갱신, R2 판단 근거 | 게이트 3종 (Windows·WSL) | T2 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/tasks/03/05-agents-md/T1-agents-md.md` | AGENTS.md 조립 | 완료 (r1·r2 PASS, `docs/reviews/03/03-5-t1-r1-r2.md`) |
| `docs/tasks/03/05-agents-md/T2-structure-check.md` | 미커밋 작업 파일 전수 구조 점검 | 완료 (리뷰 PASS, `docs/reviews/03/03-5-t2-r1.md`) |
| `docs/tasks/03/05-agents-md/T3-prefix-move.md` | 잔여 R1·R2 보정 (접두 되풀 자리 옮김) | 완료 (r1 PASS, `docs/reviews/03/03-5-t3-r1.md`) |

## AC

1. 루트 `AGENTS.md`를 읽어 규범 뒤에 붙이고, 상한 초과는 잘라 넣지 않고 길이만 표시한다.
2. 파일 없음과 읽기 실패를 구분해 표시한다.
3. 원문을 변형하지 않음을 테스트로 확인한다.
4. 게이트 3종 통과, 테스트 밖 `unwrap`/`expect`/`panic` 0건, 공개 항목에 한국어 문서 주석.

## DoD

AC 충족, 검증 통과(Windows 로컬·WSL Ubuntu 게이트 3종), 리뷰 PASS(`docs/reviews/03/`), 구조 점검 표 산출물·위반 잔여 같은 계획 이관.

## 잔여 (다음 계획 이관)

- R1 제품 경로 연결: `read_project_rules`를 CLI 실행 파일이 루프 요청에 연결한다. `crates/snap-cli/src/main.rs`는 아직 빈 실행 파일(`fn main() {}`)이고, 03-5 AC는 조립·표시 단위라 읽기 창구와 조립만 만든다. 연결은 04-1 CLI 세션 진입에서 다룬다. 근거: 01-foundation "snap-cli(입출력만 맡는 얇은 실행 파일)", 04-cli-session-context.
