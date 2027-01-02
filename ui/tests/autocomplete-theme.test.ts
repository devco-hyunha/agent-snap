// T2 자동완성(`/`, `@파일`) 단위 시험.
import assert from "node:assert/strict";
import test from "node:test";
import {
  applyFileMention,
  detectAutocompleteTrigger,
  filterFileSuggestions,
  filterSlashCommands,
} from "../src/state/prompt/autocomplete.ts";

test("맨 앞 슬래시 입력을 슬래시 명령 트리거로 감지한다", () => {
  const trigger = detectAutocompleteTrigger("/pl");
  assert.deepEqual(trigger, { kind: "slash", query: "pl" });
  assert.equal(filterSlashCommands("pl")[0]?.command, "/plan");
  assert.equal(detectAutocompleteTrigger("/plan arg"), null);
});

test("공백 뒤 @ 입력을 파일 멘션 트리거로 감지하고 경로로 치환한다", () => {
  const trigger = detectAutocompleteTrigger("수정해줘 @src/app");
  assert.deepEqual(trigger, { kind: "mention", query: "src/app", startIndex: 5, endIndex: 13 });
  const matched = filterFileSuggestions(["ui/src/app.tsx", "README.md"], "app");
  assert.deepEqual(matched, ["ui/src/app.tsx"]);
  assert.equal(applyFileMention("수정해줘 @src/app", 5, "ui/src/app.tsx"), "수정해줘 @ui/src/app.tsx ");
});
