# 플레이북: 밤샘

결론: 승인된 작업 문서를 밤새 이어 갑니다. 규칙은 `overnight-harness`가 정본이고, 이 파일은 순서만 적습니다.
경로: `.agents/skills/` 기준입니다. 도구별 스킬 경로가 다르면 하네스 문서 2절 표로 바꿉니다.
시작 읽기: `harness-router` "읽을 목록"을 따릅니다. 아래 강제 Read는 그 목록과 별도입니다.

## 강제 Read (4개 이하)

1. `.agents/skills/overnight-harness/SKILL.md`
2. `.agents/skills/build-harness/SKILL.md`
3. `.agents/skills/git-harness/SKILL.md`

## 단계

1. 시작 조건을 확인하고, 정할 것을 사용자에게 배치로 묻습니다(`overnight-harness` "시작 조건").
2. 사전 점검을 하고 결과를 사용자에게 알립니다("사전 점검").
3. 임시 브랜치를 만들고 `진행.json`을 씁니다("임시 브랜치와 커밋", "진행 기록").
4. 작업마다 `build-harness` 절차로 구현 서브와 독립 리뷰를 엽니다. PASS면 로컬 커밋하고 `진행.json`을 고칩니다.
5. 결정·정체·마감은 "작업 진행", "정체와 마감"을 따릅니다.
6. 아침 보고를 남기고, 사용자 허락 뒤 반입합니다("아침 보고와 반입").
