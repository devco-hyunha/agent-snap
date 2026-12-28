# 플레이북: 조사

결론: 조사만 하고 구현하지 않습니다. 규칙은 `research-harness`가 정본이고, 프로파일별 위임·병렬 기준은 `harness/profiles/local.md`·`cloud.md`를 따릅니다.

## 강제 Read

1. `.agents/skills/research-harness/SKILL.md`
2. `.agents/skills/delegation-brief/SKILL.md`(`local`이면 `leaves/brief-template.md` 포함)

## 단계

1. `research-harness` "실행 조건"을 확인합니다. 해당하지 않으면 이 플레이북을 쓰지 않습니다.
2. 리서치 서브를 엽니다(`local`은 위임 파일 작성·순차 1개, `cloud`는 경량 포인터·독립 주제 병렬 허용).
3. 보고를 받아 검증된 결과만 작업 문서 `## 리서치 및 설계 근거`에 남깁니다.
4. 기획으로 돌아갈 때는 `harness-router`로 돌아가 `plan.md`를 고릅니다.
