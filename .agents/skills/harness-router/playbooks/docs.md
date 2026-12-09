# 플레이북: 문서

결론: 문서·색인·포인터·사본을 고치면 연결 문서를 같은 턴에 함께 맞춥니다. 규칙은 `workspace-ops`가 정본이고, 이 파일은 순서만 적습니다.
경로: `.agents/skills/` 기준입니다. 도구별 스킬 경로가 다르면 하네스 문서 2절 표로 바꿉니다.
시작 읽기: `harness-router` "읽을 목록"을 따릅니다. 아래 강제 Read는 그 목록과 별도입니다.

## 강제 Read (4개 이하)

1. `.agents/skills/workspace-ops/SKILL.md`
2. 고칠 문서와 그 문서를 가리키는 연결 문서 전체
3. `.agents/skills/dev-principles/SKILL.md` 색인(호출 표 docs 행의 지정 잎은 그 뒤에 더 읽습니다)
4. 문장 교정 요청이면 `.agents/skills/proofread-harness/SKILL.md`

## 단계

1. 고칠 문서와 연결 문서를 처음부터 끝까지 읽고 수정 범위를 정합니다(`workspace-ops` "정본 전체 읽기와 이름 위생").
2. 추가·수정·삭제를 같은 턴에 마칩니다(`workspace-ops` "문서 연쇄").
3. 리뷰는 작업 성격을 따릅니다. 승인된 작업은 `build.md`·`review.md`, 소규모는 `fast-track.md` 조건을 봅니다. `.md`만 바뀐 경우는 `review-harness/leaves/review-scope.md` "주석만 변경"을 따릅니다.
4. 보고: 반영 경로 목록, 즉시 후속 유무, 지정 잎 보고를 남깁니다.
