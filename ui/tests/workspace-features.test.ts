// 작업 공간 기능 시험. 세션 이름 매핑·체크포인트 2플래그 변환을 검증.
import { test } from "node:test";
import assert from "node:assert/strict";
import { buildSessionNameMap, sessionLabelOf } from "../src/state/session/session-store.ts";
import { checkpointPayloadOf } from "../src/services/checkpoint.ts";

test("세션 요약 목록에서 지정 이름이 있으면 이름을, 없으면 기본 제목(새 대화)을 표시한다", () => {
  const names = buildSessionNameMap([
    { id: "s1", name: "로그인 수정" },
    { id: "s2", name: "   " },
    { id: "s3", name: null },
  ]);
  assert.equal(sessionLabelOf("s1", names), "로그인 수정");
  assert.equal(sessionLabelOf("s2", names), "새 대화");
  assert.equal(sessionLabelOf("s3", names), "새 대화");
});

test("체크포인트 3모드가 2플래그 요청 본문으로 정확히 변환된다", () => {
  assert.deepEqual(checkpointPayloadOf("both"), {
    restore_code: true,
    restore_conversation: true,
  });
  assert.deepEqual(checkpointPayloadOf("code"), {
    restore_code: true,
    restore_conversation: false,
  });
  assert.deepEqual(checkpointPayloadOf("conversation"), {
    restore_code: false,
    restore_conversation: true,
  });
});
