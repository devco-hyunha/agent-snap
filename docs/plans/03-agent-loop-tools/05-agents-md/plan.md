# 03-5 AGENTS.md 읽기 조립: 상세 기획

- 상태: 계획
- 상위 문서: [../../03-agent-loop-tools.md](../../03-agent-loop-tools.md), 선행: [03-2](../02-agent-loop/plan.md)

## 목적

작업 폴더의 `AGENTS.md`를 읽어 프로젝트 지시를 시스템 프롬프트에 조립한다. 03은 04 규칙 계층 설계에 앞서 최소 형태만 쓴다.

## 범위(In)

- 루트 `AGENTS.md` 단일 파일만 읽기.
- 조립 순서: 규범(시스템 프롬프트) 뒤에 AGENTS.md 원문을 붙임. 컨텍스트 앞머리 유지.
- 상한 초과 시 길이 표시만(Codex와 잘 달리 잘라 넣지 않음).
- 읽기 실패는 화면 창구와 요청 기록 두 곳에 표시하고 파일 없음과 구분한다.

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

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/tasks/03/05-agents-md/T1-agents-md.md` | AGENTS.md 조립 | 계획 |
| `docs/tasks/03/05-agents-md/T2-structure-check.md` | 미커밋 작업 파일 전수 구조 점검 | 계획 |

## AC

1. 루트 `AGENTS.md`를 읽어 규범 뒤에 붙이고, 상한 초과는 잘라 넣지 않고 길이만 표시한다.
2. 파일 없음과 읽기 실패를 구분해 표시한다.
3. 원문을 변형하지 않음을 테스트로 확인한다.
4. 게이트 3종 통과, 테스트 밖 `unwrap`/`expect`/`panic` 0건, 공개 항목에 한국어 문서 주석.

## DoD

AC 충족, 검증 통과(Windows 로컬·WSL Ubuntu 게이트 3종), 리뷰 PASS(`docs/reviews/03/`), 구조 점검 표 산출물·위반 잔여 같은 계획 이관.
