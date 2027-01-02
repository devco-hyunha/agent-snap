# 플레이북: 리뷰

결론: 자동 검증(1차 게이트)과 독립 리뷰(2차 게이트)로 판정합니다. 규칙은 `review-harness`, 프로파일별 판정 기준은 `harness/profiles/local.md`·`cloud.md`가 정본입니다.

## 강제 Read

1. `.agents/skills/review-harness/SKILL.md`
2. `.agents/skills/review-harness/leaves/review-scope.md`
3. `.agents/skills/dev-principles/SKILL.md` 및 `leaves/core.md`(해당 영역이면 조건부 잎 추가)
4. 독립 리뷰 위임 시 `.agents/skills/delegation-brief/SKILL.md`

## 메인 단계

1. 독립 리뷰 세션을 엽니다(`local`은 위임 파일 필수, `cloud`는 경량 포인터 허용). 재리뷰면 `review-scope.md` 3번 항목을 전달합니다.
2. 판정을 작업 문서에 남깁니다(`build-harness` "상태 갱신"). 미달이면 `build.md`로 보정합니다.

## 리뷰 세션 단계

1. 자동 검증 명령을 직접 다시 실행하고 확인 단위 표(`review-scope.md`)를 측정합니다.
2. 변경 파일을 직접 열어 체크리스트·자동 검증 미포함 하네스 규칙(주석·SRP·시험 트리 분리·문서 정합)·목적 적합성·`파일→책임` 맵을 확인합니다. 계획 마감 단계(T-FIN/T-END)면 `review-harness` "계획 마감 구조 점검" 표를 작성합니다.
3. 프로파일 기준(`local`·`cloud` Tier 3은 지적 0건 PASS, `cloud` Tier 2는 `critical`·`major` 0건 + 차단 `minor`는 PASS 전 인라인 즉시 수정 후 자동 검증·변경 직접 확인으로 PASS·단순 개선 `minor`만 메모 후 PASS)으로 판정합니다.
4. 보고: 판정 한 줄, 지적(경로·식별자·원문), 확인 단위 표, 확인한 잎, 문서 반영 목록.
