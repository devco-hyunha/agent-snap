# snap

로컬 LLM용 독립 코딩 에이전트입니다.

<!-- agent-harness:begin -->
## 기획·개발 하네스 핵심 규칙

정본은 harness/HARNESS.md입니다. 스킬(14): harness-router, plan-harness, project-plan-harness, build-harness, dev-principles, review-harness, structure-check-harness, delegation-brief, eli5-clarity, proofread-harness, overnight-harness, research-harness, git-harness, workspace-ops. 분기: harness-router→playbooks/. 위임은 위임 파일·자기점검 하네스 칸이 필수입니다(delegation-brief).

### 공통 핵심 (전원 필수, HARNESS.md 1절)
- 요청·전환 시 harness-router로 플레이북 하나만 읽습니다. 동시 둘 이상 서브 금지·순차 허용.
- 판단 정본(하네스·오버레이·작업 문서·플레이북/스킬)은 메인이 직접 읽고, 잡음 절약은 대량 검색·긴 로그·리서치에만 둡니다.
- 사용자 언어·eli5-clarity를 씁니다(존댓말=응답·지시·보고·문서·커밋, 코드 주석=쉬운 명사형 한 줄). 한자·외국어 서술·U+FFFD 금지. 코드·경로·명령·식별자·인용은 원문 유지.
- 마커와 harness/HARNESS.md는 읽기 전용이며, 고유 규칙은 마커 바깥 `## 프로젝트 오버레이`(또는 docs/PROJECT_RULES.md)에 둡니다. 더 엄격한 오버레이 우선, 완화는 `[안전 예외 승인: N번]` 명시 때만 허용합니다. harness/VERSION·.gitattributes(`eol=lf`)를 함께 둡니다.

### 승인·안전 6원칙 (전원 필수, HARNESS.md 5절)
1. 기획 승인 전 코드를 쓰지 않습니다.
2. 구현 중 멈춤은 새 권한·비가역(파일 삭제 포함, .local/trash/ 이동 제외)·보안·제품 결과 변경·동일 지적 2회 보정 후 미달뿐입니다. 파일 삭제 요청·수행·보고 시 대상·이유·근거를 설명하며, 휴지통은 승인 없이 이동·기록하고 영구 삭제만 사용자 요청으로 합니다(workspace-ops).
3. 커밋·푸시·병합은 사용자 허락이 필요합니다. 허락은 작업 문서 전체 PASS 뒤 한 번만 묻고, 작업마다 묻지 않습니다. 밤샘 요청 시 overnight/<날짜> 임시 로컬 브랜치의 작업별 독립 리뷰 PASS 뒤 로컬 커밋(작업 문서가 허용한 시작 전 변경분 첫 커밋 1회 포함)만 예외이며, 푸시·병합·기존 브랜치 커밋은 항상 허락이 필요합니다. 그 밖 완화는 `[안전 예외 승인: 3번]`만 허용합니다(skills/git-harness/SKILL.md).
4. 비밀 값·.env를 커밋·로그에 남기지 않습니다.
5. 리뷰 없이 PASS하지 않으며(표준=독립 리뷰, Fast-track=메인 셀프), 리뷰 지적을 임의로 기각하지 않습니다.
6. 미지시 코드·파일을 만들지 않습니다. 임시 스크립트는 `.local/tmp/`에만 만들고, 작업 문서 전체가 done이 될 때까지 남기고 재사용하며, 같은 목적은 새로 만들지 않고 고쳐서 씁니다. 완료 때 한꺼번에 휴지통으로 옮깁니다. 짧은 검증은 -c 인라인을 씁니다. 같은 파일 동시 편집을 금지합니다.
<!-- agent-harness:end -->

## 프로젝트 오버레이

- 오버레이 본문: `harness/PROJECT_RULES.md` (하네스 정본은 `harness/HARNESS.md`).
- 하네스 원본: `https://github.com/devco-hyunha/agent-harness`(public 저장소)를 원본으로 쓴다.
