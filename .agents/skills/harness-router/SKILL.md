---
name: harness-router
description: 하네스 작업을 시작하거나 단계를 바꿀 때 씁니다. 플레이북 하나를 고르고 읽을 문서를 끝까지 읽습니다.
---

# harness-router (시작 확인과 플레이북 분기)

결론: 작업을 시작하거나 단계를 바꿀 때마다 이 스킬로 돌아옵니다. 분기 표에서 플레이북 하나를 고르고, 읽을 목록을 처음부터 끝까지 읽은 뒤 일을 시작합니다. 플레이북과 잎은 자동 스킬이 아닙니다.

## 읽을 목록

1. `harness/HARNESS.md` 전체
2. 프로젝트 오버레이(`AGENTS.md`의 `## 프로젝트 오버레이`, `docs/PROJECT_RULES.md`, 로컬 `docs/INDEX.md` 중 있는 것)
3. 고른 플레이북
4. 작업 문서 전체와, 작업 문서가 가리키는 기획 문서·연결 문서 전체(작업 문서가 있을 때). 전체는 작업 문서의 정본 부분(목적·확정·작업 절·AC·상태)을 뜻하고, 기록 log(`.local/logs/<플랜 이름>/`)는 기록 대조 대상이 위임 파일에 명시된 리뷰만 읽습니다

- 문서마다 처음부터 끝까지 읽습니다. 검색 결과나 요약으로 대신하지 않습니다. 길면 나눠서 끝까지 읽습니다.
- 첫 보고에 읽은 문서 경로 목록을 적고 나서 일을 시작합니다.
- 플레이북의 강제 Read(4개 이하)는 이 목록과 별도입니다. 그 플레이북 단계에서 읽습니다.

## 분기 표

| 신호 | 플레이북 |
|---|---|
| 조사·논문·벤치마크·학술 근거 | `.agents/skills/harness-router/playbooks/research.md` |
| 기획·작업 문서·승인 전 | `.agents/skills/harness-router/playbooks/plan.md` |
| 승인된 구현·보정 | `.agents/skills/harness-router/playbooks/build.md` |
| 리뷰·재리뷰·판정 | `.agents/skills/harness-router/playbooks/review.md` |
| 문서·색인·연쇄·교정 | `.agents/skills/harness-router/playbooks/docs.md` |
| 소규모 단순 수정(조건은 그 플레이북) | `.agents/skills/harness-router/playbooks/fast-track.md` |
| 설치·업데이트·복사 적용 | `.agents/skills/harness-router/playbooks/install-sync.md` |
| 밤샘·자러 갈게·아침까지 해 놔 | `.agents/skills/harness-router/playbooks/overnight.md` |

경로: `.agents/skills/` 기준입니다. 도구별 스킬 경로가 다르면 하네스 문서 2절 표로 바꿉니다. 저장소 정본은 `skills/harness-router/playbooks/`입니다(3벌 동기화).

## 규칙

1. 신호에 맞는 행 하나만 고릅니다. 애매하면 사용자에게 한 줄로 묻습니다.
2. 고른 플레이북은 직접 읽습니다. 표나 기억으로 대신하지 않습니다.
3. 단계가 바뀌면(기획→구현→리뷰 등) 이 스킬로 돌아와 다시 고르고, 읽을 목록을 다시 읽습니다.
4. 승인의 뜻은 하네스 문서 4절, 동시 서브 금지는 2절을 따릅니다.
5. 메인의 의무 행동(정본 읽기, 위임 파일 작성, 독립 리뷰 열기, 작업 문서 갱신)은 사용자에게 허락을 묻지 않고 합니다.

프로젝트 규칙 우선은 하네스 문서 1절, 승인·안전은 5절을 따릅니다. (하네스 문서: harness/HARNESS.md)
