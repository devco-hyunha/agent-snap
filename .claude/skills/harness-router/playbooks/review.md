# 플레이북: 리뷰

결론: 구현 맥락이 없는 독립 리뷰 세션이 검증을 다시 돌리고 판정합니다. 리뷰 세션은 파일을 고치지 않습니다. 규칙은 `review-harness`가 정본이고, 이 파일은 순서만 적습니다.
경로: `.agents/skills/` 기준입니다. 도구별 스킬 경로가 다르면 하네스 문서 2절 표로 바꿉니다.
시작 읽기: `harness-router` "읽을 목록"을 따릅니다. 작업 문서 전체는 정본 부분(목적·확정·작업 절·AC·상태)을 뜻합니다. 아래 강제 Read는 그 목록과 별도입니다.

## 강제 Read (4개 이하)

1. `.agents/skills/review-harness/SKILL.md`
2. `.agents/skills/review-harness/leaves/review-scope.md`
3. `.agents/skills/delegation-brief/SKILL.md`
4. `.agents/skills/dev-principles/SKILL.md` 색인(호출 표 review 행의 지정 잎은 그 뒤에 더 읽습니다)

## 메인 단계

1. 리뷰 위임 파일을 쓰고 독립 리뷰 서브 하나를 엽니다(`delegation-brief`). 재리뷰면 `review-scope.md` "리뷰 범위" 3번 항목을 위임 파일에 넣습니다.
2. 판정을 받아 작업 문서에 남깁니다(`build-harness` "상태 갱신"). 미달이면 `harness-router`로 돌아가 `build.md`로 보정합니다.

## 리뷰 세션 단계

1. 위임 파일의 읽을 문서를 끝까지 읽습니다.
2. 검증 명령을 직접 다시 실행하고, 확인 단위 표를 이번 라운드에 측정합니다(`review-scope.md`).
3. 체크리스트와 목적 적합성을 보고, 구현 보고의 `파일→책임` 맵이 실제 파일과 맞는지 봅니다(`review-harness`, `build-harness`).
4. 판정과 심각도는 `review-harness` "심각도"·"판정·산출물"을 따릅니다.
5. 보고: 판정 한 줄, 지적(경로·식별자·원문), 확인 단위 표 측정, 지정 잎 보고, 문서 반영 목록을 남깁니다.
