# 플레이북: 기획

결론: 승인된 작업 문서가 생기기 전에는 코드를 쓰지 않습니다(경량 작업의 작업 문서 생략 기준은 각 프로파일 정본 준수). 절차는 `plan-harness`가 정본입니다.

## 강제 Read

1. `.agents/skills/plan-harness/SKILL.md`
2. `.agents/skills/research-harness/SKILL.md` "실행 조건"
3. 제품·흐름·ui 기획이 먼저 필요하면 `.agents/skills/project-plan-harness/SKILL.md`

## 단계

1. Research Gate 조건이면 `harness-router`로 돌아가 `research.md`를 먼저 따릅니다.
2. 질문은 `harness/HARNESS.md` 1절 "게이트 대화"를 따릅니다.
3. `plan-harness` "인터뷰 종료 조건"을 채우면 작업 문서 초안을 보이고 승인을 요청합니다(`HARNESS.md` 5절 1번).
4. 문서를 고치면 `workspace-ops` "문서 연쇄"를 따릅니다.
5. 보고: 작업 문서 경로와 승인 대기·완료를 남깁니다.
