// 변경사항 store 시험. 로드, 아코디언 토글, 상한 접힘 계산, 코멘트 등록을 확인한다.
import { test } from "node:test";
import assert from "node:assert/strict";
import { createDiffStore, countFileLines, overflowLines } from "../src/state/diff/diff.ts";
import { DIFF_MAX_LINES_PER_FILE } from "../src/constants/diff.constants.ts";
import type { DiffResponse } from "../src/types/diff.types.ts";

const fileOf = (lines: number, path = "a.txt") => ({
  path,
  hunks: Array.from({ length: Math.ceil(lines / 100) }, (_, h) => ({
    header: `@@ -1,100 +1,100 @@`,
    lines: Array.from({ length: Math.min(100, lines - h * 100) }, (_, i) => ({
      kind: "context" as const,
      old_number: h * 100 + i + 1,
      new_number: h * 100 + i + 1,
      text: `line${h * 100 + i + 1}`,
    })),
  })),
});

const response = (files: DiffResponse["files"]): DiffResponse => ({ files });

test("refresh: 서버 diff 목록을 상태에 채운다", async () => {
  const store = createDiffStore({
    list: async () => response([fileOf(3)]),
    addComment: async () => undefined,
  });

  await store.refresh();

  assert.equal(store.state.files.length, 1);
  assert.equal(store.state.files[0]?.path, "a.txt");
});

test("toggleFile: 같은 경로를 두 번 누르면 접힘이 원래대로 돌아온다", async () => {
  const store = createDiffStore({
    list: async () => response([fileOf(3)]),
    addComment: async () => undefined,
  });
  await store.refresh();

  store.toggleFile("a.txt");
  assert.equal(store.state.collapsed["a.txt"], true);
  store.toggleFile("a.txt");
  assert.equal(store.state.collapsed["a.txt"], false);
});

test("상한 계산: 400줄을 넘는 분만 접힘 줄 수로 센다", () => {
  assert.equal(countFileLines(fileOf(DIFF_MAX_LINES_PER_FILE).hunks), DIFF_MAX_LINES_PER_FILE);
  assert.equal(overflowLines(DIFF_MAX_LINES_PER_FILE), 0);
  assert.equal(overflowLines(DIFF_MAX_LINES_PER_FILE + 120), 120);
});

test("addComment: 빈 코멘트는 보내지 않고 채운 코멘트는 서비스로 보낸다", async () => {
  const sent: Array<[string, number, string]> = [];
  const store = createDiffStore({
    list: async () => response([]),
    addComment: async (file, line, text) => {
      sent.push([file, line, text]);
    },
  });

  await store.addComment("a.txt", 2, "   ");
  assert.equal(sent.length, 0);
  await store.addComment("a.txt", 2, "확인 필요");
  assert.deepEqual(sent, [["a.txt", 2, "확인 필요"]]);
});