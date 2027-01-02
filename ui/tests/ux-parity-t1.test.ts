import { describe, it } from "node:test";
import assert from "node:assert/strict";
import {
  applyFileMention,
  detectAutocompleteTrigger,
  filterCustomCommands,
  filterSlashCommands,
} from "../src/state/prompt/autocomplete.ts";
import {
  createInitialHistory,
  navigateHistory,
  pushHistoryEntry,
} from "../src/state/prompt/history.ts";
import { checkIsInput } from "../src/components/shortcuts/engine/check-is-input.ts";

describe("ux-parity T1: mid-cursor @ autocomplete", () => {
  it("detects @ token in the middle of text using cursorPos", () => {
    const text = "수정해줘 @src/ma 그리고 테스트 돌려줘";
    const cursorPos = "수정해줘 @src/ma".length;
    const tr = detectAutocompleteTrigger(text, cursorPos);
    assert.deepEqual(tr, {
      kind: "mention",
      query: "src/ma",
      startIndex: 5,
      endIndex: cursorPos,
    });
    const replaced = applyFileMention(text, tr.startIndex, "src/main.rs", tr.endIndex);
    assert.equal(replaced, "수정해줘 @src/main.rs 그리고 테스트 돌려줘");
  });

  it("includes /models and extended slash commands", () => {
    const models = filterSlashCommands("mod");
    assert.ok(models.some((item) => item.command === "/models"));
    assert.ok(filterSlashCommands("new").some((item) => item.command === "/new"));
    assert.ok(filterSlashCommands("undo").some((item) => item.command === "/undo"));
    assert.ok(filterSlashCommands("diff").some((item) => item.command === "/diff"));
    assert.ok(filterSlashCommands("exp").some((item) => item.command === "/export"));
  });

  it("filters custom slash commands by name or description", () => {
    const customs = [
      { command: "/review", description: "코드 리뷰", content: "리뷰해줘", source: "project" as const },
    ];
    assert.equal(filterCustomCommands(customs, "rev").length, 1);
    assert.equal(filterCustomCommands(customs, "리뷰").length, 1);
  });
});

describe("ux-parity T1: prompt history navigation", () => {
  it("navigates up and down and restores current draft", () => {
    let h = createInitialHistory();
    h = pushHistoryEntry(h, "first prompt");
    h = pushHistoryEntry(h, "second prompt");

    const up1 = navigateHistory(h, "up", "typing draft");
    assert.ok(up1);
    assert.equal(up1.text, "second prompt");

    const up2 = navigateHistory(up1.state, "up", up1.text);
    assert.ok(up2);
    assert.equal(up2.text, "first prompt");

    const down1 = navigateHistory(up2.state, "down", up2.text);
    assert.ok(down1);
    assert.equal(down1.text, "second prompt");

    const down2 = navigateHistory(down1.state, "down", down1.text);
    assert.ok(down2);
    assert.equal(down2.text, "typing draft");
  });
});

describe("ux-parity T1: checkIsInput contentEditable guard", () => {
  it("treats contentEditable elements as input targets", () => {
    assert.equal(checkIsInput({ isContentEditable: true, tagName: "DIV" } as unknown as EventTarget), true);
    assert.equal(checkIsInput({ isContentEditable: false, tagName: "DIV" } as unknown as EventTarget), false);
    assert.equal(checkIsInput({ isContentEditable: false, tagName: "TEXTAREA" } as unknown as EventTarget), true);
  });
});
