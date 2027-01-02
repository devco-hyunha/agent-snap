# 10-voice 음성 입력: 상세 명세

- 상태: 계획 (결정 89·94·112 기준 정합 완료, 2027-01-02)
- 상위: [plan.md](plan.md)

## AC

1. Given Tauri WebView2/webkit2gtk 앱, When T1 실측과 음성 켜기를 실행하면, `navigator.gpu` 실측 기록·HF 승인 기반 모델 다운로드(진행률·취소)·SHA-256 검증이 동작하고 WebGPU 또는 WASM 폴백 여부가 화면에 표시된다.
2. Given 모델 다운로드가 실패한 상태, When 음성 입력을 시도하면, 실패 이유가 표시되고 텍스트 입력은 정상 유지된다.
3. Given WebView 마이크 권한이 허용된 상태, When Push-to-talk 또는 토글 단축키로 말하고 설정된 무음 시간(기본 1초)이 지나면, 입력 레벨 표시와 함께 문장이 확정된다.
4. Given 정제 설정(`GET/POST /settings` 영속, 기본 꺼짐)을 켜거나 끌 때, When 받아쓰기가 끝나면, 켬은 로컬 모델 정제 + 용어 사전 적용 결과를, 끔은 STT 원문을 입력창에 넣는다.
5. Given 용어 사전 파일 및 편집 UI, When 사용자가 용어를 바꾸면, 다음 정제 결과에 즉시 반영된다(하드코딩 없음).
6. Given 음성 경로 전체, When 코드를 검사하면, `llama-server` 호출과 모델 파일 저장소 커밋이 없다.
7. Given 통합 완료 앱(`09-integration` 후속), When 음성 포함 종단 시나리오(받아쓰기 → 정제 → 입력창 반영)를 돌리면 WebGPU·WASM 폴백 경로 모두 통과한다.

## 금지

- `llama-server` 구동, TTS·음성 명령, 모델 파일 저장소 커밋, 용어 사전 하드코딩, 정제 기본 켜기.
- 내장 브라우저 `Take control` 혼입(결정 89: 별도 단계 `12d`).
