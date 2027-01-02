# 플레이북: 구현

결론: 승인된 작업만 구현합니다. 절차는 `build-harness`, 프로파일별 실행·병렬·분기 기준은 `harness/profiles/local.md` 또는 `harness/profiles/cloud.md`가 정본입니다.

## 강제 Read

1. `.agents/skills/build-harness/SKILL.md`
2. `.agents/skills/dev-principles/SKILL.md` 및 `leaves/core.md`(해당 영역이면 조건부 잎 추가)
3. `.agents/skills/eli5-clarity/SKILL.md`("코드 주석·독스트링")
4. 위임이 필요하면 `.agents/skills/delegation-brief/SKILL.md`(`local`이면 `leaves/brief-template.md` 포함)

## 단계

1. 프로파일별 작업 분기를 확인합니다(`local` Fast-track / `cloud` Tier 1~3).
2. `local` 표준 작업과 `cloud` Tier 3은 구현 서브에 위임합니다(`delegation-brief`). `cloud` Tier 1~2는 프로파일 기준에 따라 메인이 직접 구현하거나 서브에 위임합니다.
3. 구현·자동 검증(시험·린트·검증 스크립트)·문서 연쇄(`workspace-ops`)·주석 점검(명사형 한 줄·`~다` 0건·제약·수명만 최대 2줄)·`파일→책임` 맵(경량·문서·주석만 변경은 예외 사유 1줄)·지정 잎 확인을 마치고, 보고에 확인한 잎·주석 점검·`파일→책임` 맵(예외 시 사유 1줄)·문서 연쇄 반영 목록 체크줄을 남깁니다.
4. 프로파일이 독립 리뷰를 요구하면 `harness-router`로 돌아가 `review.md`로 넘깁니다.
5. 미달이면 보정 후 재리뷰하고, PASS면 상태를 갱신해 다음 작업으로 연속 진행합니다.
