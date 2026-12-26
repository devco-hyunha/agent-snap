# 결정 108: 큐 수정·취소 API

- 날짜: 2026-12-26
- 결정자: 사용자
- 관련: 결정 83(큐), 06-2 서버 확장

## 배경

06-3 클라이언트 독립 리뷰 R1에서 큐 항목의 시작 전 수정·취소 기능이 프론트에 배선되지 않았다는 지적이 있었다. 확인 결과 서버에 큐 수정·취소 API가 없어 클라이언트에서 동작하지 않았다.

## 결정

서버에 큐 항목 수정·취소 API를 추가한다.

### 추가할 라우트

1. **PUT /sessions/{id}/queue/{index}**
   - 큐의 해당 인덱스 항목을 새 메시지로 수정
   - 요청 본문: `{ "message": "수정할 내용" }`
   - 응답: 수정된 큐 상태

2. **DELETE /sessions/{id}/queue/{index}**
   - 큐의 해당 인덱스 항목 삭제
   - 응답: 삭제된 큐 상태

### QueueBoard 변경

- `update(session_id: &str, index: usize, message: &str) -> Result<(), UpdateError>`
- `remove(session_id: &str, index: usize) -> Result<String, RemoveError>`

## 근거

- 06-3 계획의 "큐 동작 완성(시작 전 수정·취소)" 범위 충족
- caprock·spartito·vibe-kanban 등 참고 앱의 큐 관리 관행
- 기존 06-2 큐 계약(결정 83)의 확장이지 변경이 아님

## 영향

- 06-3 클라이언트 T9 작업의 실제 동작 가능
- 서버 테스트 추가 필요