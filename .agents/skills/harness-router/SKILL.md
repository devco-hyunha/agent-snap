---
name: harness-router
description: 하네스 작업을 시작하거나 단계를 바꿀 때 씁니다. 프로파일을 판별하고 플레이북·스킬 하나를 고릅니다.
---

# harness-router (시작 확인 · 프로파일 분기)

결론: 작업을 시작하거나 단계를 바꿀 때 프로파일(`cloud` / `local`)을 확인하고, 아래 표에서 플레이북·스킬 하나를 고릅니다. 플레이북과 잎은 자동 스킬이 아닙니다.

## 시작 확인

1. **프로파일 판별**: `harness/HARNESS.md` 2절 순서로 `cloud` 또는 `local`을 정하고 첫 응답에 `[profile: cloud]` 또는 `[profile: local]`을 표기합니다.
2. **읽을 목록** (읽기 방식은 선택된 프로파일 정본 준수: `local`은 매번 끝까지 재읽기, `cloud`는 세션 내 1회 읽기 + 변경분/관련 파일 중심이되 단계 진입 시 아직 읽지 않은 해당 단계 필수 정본은 반드시 직접 읽기):
   - `harness/HARNESS.md` 및 해당 프로파일(`harness/profiles/local.md` 또는 `harness/profiles/cloud.md`)
   - 프로젝트 오버레이(`AGENTS.md` `## 프로젝트 오버레이`, `harness/PROJECT_RULES.md`, 로컬 `docs/INDEX.md` 중 있는 것)
   - 고른 플레이북·스킬과 관련 작업·기획 문서 정본(log 읽기는 리뷰 위임에 기록 대조 대상 명시 시만)
3. `local` 프로파일은 첫 보고에 읽은 문서 경로 목록을 적고 시작합니다.

## 분기 표

| 신호 | 플레이북·스킬 |
|---|---|
| 조사·논문·벤치마크·학술 근거 | `.agents/skills/harness-router/playbooks/research.md` |
| 기획·작업 문서·승인 전 | `.agents/skills/harness-router/playbooks/plan.md` |
| 승인된 구현·보정 | `.agents/skills/harness-router/playbooks/build.md` |
| 리뷰·재리뷰·계획 마감 구조 점검 | `.agents/skills/harness-router/playbooks/review.md` |
| 문서·색인·연쇄·교정 | `.agents/skills/harness-router/playbooks/docs.md` |
| 밤샘·자러 갈게·아침까지 해 놔 | `.agents/skills/harness-router/playbooks/overnight.md` |
| 커밋·브랜치·PR·병합 | `.agents/skills/git-harness/SKILL.md` |

- 경량 작업(`local` Fast-track / `cloud` Tier 1)은 별도 플레이북 없이 각 프로파일 정본의 분기 기준을 따릅니다.
- 하네스 설치·업데이트는 원본 저장소 `README.md`의 해당 절을 따릅니다.
- 경로는 `.agents/skills/` 기준이며 도구별 경로는 `harness/HARNESS.md` 3절 표를 따릅니다.

## 규칙

1. 신호에 맞는 행 하나만 고릅니다. 애매하면 사용자에게 한 줄로 묻습니다.
2. 단계가 바뀌면 이 스킬로 돌아와 다음 플레이북·스킬을 고릅니다.
3. 메인의 의무 행동(프로파일 판별, 정본 확인, 필요 시 위임·리뷰, 작업 문서 갱신)은 허락을 묻지 않고 합니다.
