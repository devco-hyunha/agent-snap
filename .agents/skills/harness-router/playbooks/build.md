# 플레이북: 구현

결론: 승인된 작업만 구현합니다. 표준은 구현 서브 → 독립 리뷰(순차)입니다. 절차는 `build-harness`가 정본이고, 이 파일은 순서만 적습니다.
경로: `.agents/skills/` 기준입니다. 도구별 스킬 경로가 다르면 하네스 문서 2절 표로 바꿉니다.
시작 읽기: `harness-router` "읽을 목록"을 따릅니다. 작업 문서 전체는 정본 부분(목적·확정·작업 절·AC·상태)을 뜻합니다. 아래 강제 Read는 그 목록과 별도입니다.

## 강제 Read (4개 이하)

1. `.agents/skills/build-harness/SKILL.md`
2. `.agents/skills/delegation-brief/SKILL.md`
3. `.agents/skills/delegation-brief/leaves/brief-template.md`
4. `.agents/skills/dev-principles/SKILL.md` 색인(호출 표 build 행의 지정 잎은 그 뒤에 더 읽습니다)

## 단계

1. 승인과 Fast-track 조건을 확인합니다(`build-harness` "표준 절차" 1·2번).
2. 위임 파일을 쓰고 호출 직전 점검을 마친 뒤 구현 서브 하나를 엽니다(`delegation-brief`).
3. 구현 보고에 읽었음 증명, 검증 결과, `파일→책임` 맵 또는 예외 사유 1줄, 지정 잎 보고가 있는지 봅니다.
4. 구현이 끝나면 `harness-router`로 돌아가 `review.md`로 독립 리뷰를 엽니다.
5. 미달이면 보정 서브를 열고 다시 리뷰합니다. 끊김·실패는 `build-harness` "실패 처리"를 따릅니다.
6. PASS면 `build-harness` "상태 갱신"을 하고, 하네스 문서 3절 "연속 진행"대로 다음 작업으로 갑니다.
