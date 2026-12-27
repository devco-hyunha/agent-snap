# 06-5 음성 입력: 상세 기획

- 상태: 계획
- 상위 문서: [../../06-ui.md](../../06-ui.md)
- 선행: 06-3 클라이언트(Tauri 2 + SolidJS, 결정 94)
- 브랜치: `feature/agent-voice`

## 목적

브라우저 WebGPU 워커에서 Cohere Transcribe 2.0 Nano(ONNX q4)를 돌려 실시간 받아쓰기를 넣고, STT 원문을 로컬 모델로 문장 정제해 입력창에 넣는다(결정 85·87). llama-server는 쓰지 않는다.

## 근거(선행 계획 잔여)

- 상위 06 계획 「재현 검토 결과」 절의 결정 85 행과 결정 85 원문을 이 세부 계획이 받는다.
- 결정 85: Cohere Transcribe 2.0 Nano(Apache-2.0, 450M, ONNX q4 286MB, 실시간 스트리밍). llama-server는 비-STT라 배제.
- 결정 87: 받아쓰기 AI 정제 + 용어 사전(orca식).
- 리서치: `.local/research/06-analysis/voice/asr-model-compare.md`(벤치마크 표), Earshot 구조(이식 대상).

## 범위(In)

- `getUserMedia`로 마이크 입력을 받는다.
- ONNX Runtime Web 워커에서 Cohere Transcribe 2.0 Nano(ONNX q4)를 돌린다. WebGPU 기본, WASM 폴백.
- 실시간 받아쓰기: 무음 1초 후 문장 확정.
- 받아쓰기 정제(결정 87): STT 원문을 로컬 모델 호출로 문장 정제 + 용어 사전. **옵트인**(꺼둘 수 있다).
- secure context 확인: `snap ui` 로컬 서버는 localhost라 충족(결정 85).
- 입력창 연동: 받아쓰기·정제 결과를 06-3 입력창에 넣는다.

## 비범위(Out)

- llama-server 구동(결정 85에서 배제).
- TTS·음성 출력.
- 음성 명령(에이전트 제어). 받음말 입력만.
- `snap ui` 통합·슬립 방지(06-6).

## 설계 요약

- 워커는 별도 JS 모듈로 두고 프론트(SolidJS)에서 그 워커를 부른다. 모델 로딩·추론은 워커가 owns한다.
- WebGPU가 없으면 WASM 폴백으로 돌고, 폴백 여부를 UI에 밝힌다.
- 정제는 옵트인 설정이다. 꺼져 있으면 STT 원문이 그대로 입력창에 간다.
- 용어 사전은 파일로 두고 사용자가 고친다(하드코딩 금지).
- 모델 파일은 사용자 설정 폴더에 두고 처음 실행 때 받는다. 저장소에는 넣지 않는다(크기 286MB, q4).
- 금지: 06-1 분석 재실행, llama-server, TTS, 07~10 기능.

## 착수 전 점검 항목 표

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `harness/HARNESS.md` | 5절 6원칙 | 승인 전에는 문서만 쓴다 | 확인 (2026-12-22) | 해당 없음 |
| 결정 85(리서치 확인분) | Cohere Nano 450M, ONNX q4 286MB, Apache-2.0, 스트리밍 | llama-server 배제, 저장소에 모델 안 넣음 | 확인 (2026-12-22) | 결정 85 |
| `.local/research/06-analysis/voice/asr-model-compare.md` | 벤치마크 표 | WebGPU 기본 + WASM 폴백 | 확인 (2026-12-22) | - |
| `docs/plans/06-ui.md` | 「재현 검토 결과」 절의 결정 85 행 | secure context는 localhost 충족 | 확인 (2026-12-22) | 결정 85 |
| 결정 87 | 정제·용어 사전 | 옵트인, 용어 사전 파일로 | 확인 (2026-12-22) | 결정 87 |

## 리스크

- **모델이 286MB(q4)라 첫 실행에 내려받기가 필요하다**(결정 85 미해결 항목). 내려받기 진행과 실패 처리를 T1에 넣고, 실패하면 텍스트 입력으로 계속 쓸 수 있어야 한다.
- WebGPU 미지원 브라우저·드라이버에서 폴백 품질이 떨어질 수 있다. 폴백 여부를 UI에 밝히고 벤치마크 표와 견줘 기록한다.
- 마크다운 코드·경로를 voice-optimized 프롬프트로 유지하는 문제(결정 85)는 정제 단계에서 확인하고 결과를 남긴다.
- secure context는 localhost에서 충족하지만, 외부 주소로 서버를 열면(TLS, 결정 76) 확인이 필요하다.

## 작업계획

| 단계 | 범위 | 금지 | 산출물 | 검증 명령 |
|---|---|---|---|---|
| T1 | 모델 내려받기 + 워커 골격(WebGPU 기본·WASM 폴백) | 저장소에 모델 파일 커밋 | 워커 골격 | 워커 로딩, 폴백 여부 표시 |
| T2 | 마이크 입력 + 실시간 받아쓰기(무음 1초 확정) | TTS·음성 명령 | 받아쓰기 | 마이크 입력 → 문장 확정 |
| T3 | 받아쓰기 정제(옵트인) + 용어 사전 | 기본으로 켜기, 용어 하드코딩 | 정제 결과 | 켜고 끌 때 각각 결과 확인 |
| T4 | 입력창 연동 + 코드·경로 품질 확인 | 06-6 통합(`snap ui`) | 입력창 반영 | 받아쓰기가 입력창에 들어옴 |
| T-FIN | 구조 점검 | - | 구조 점검 표 | 커밋되지 않은 모든 파일 표 작성 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `crates/snap-core/src/client/voice/` | 음성 워커 연동(프론트 브리지 측) | 계획 |
| `crates/snap-core/client-assets/voice/` | ONNX 워커 JS 모듈·용어 사전 | 계획 |
| `docs/tasks/06/05-voice/T1-voice-worker.md` | 라운드 보고 | 계획 |
| `docs/tasks/06/05-voice/T2-dictation.md` | 라운드 보고 | 계획 |
| `docs/tasks/06/05-voice/T3-refine.md` | 라운드 보고 | 계획 |
| `docs/tasks/06/05-voice/T4-input-wiring.md` | 라운드 보고 | 계획 |
| `docs/tasks/06/05-voice/T-FIN-structure-check.md` | 구조 점검 표 | 계획 |

## DoD

- 브라우저 WebGPU에서 Cohere Nano가 돌아 받아쓰기가 동작한다. 미지원이면 WASM 폴백이 돌고 폴백 여부를 밝힌다.
- 무음 1초 후 문장이 확정된다.
- 정제가 켜져 있으면 원문이 정제되고, 꺼져 있으면 원문이 그대로 간다.
- 용어 사전이 파일로 바뀌고 하드코딩이 없다.
- 모델 파일이 저장소에 커밋되지 않는다(사용자 설정 폴더에 받는다).
- llama-server가 쓰이지 않는다.
- 게이트 3종(Windows·WSL 각 1회) 통과.
- 리뷰 PASS.
