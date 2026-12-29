// T5 파일 뷰어 확장자 판별·문법 강조 안전 단위 시험.
import assert from "node:assert/strict";
import test from "node:test";
import { detectFileLanguage, highlightFileLines } from "../src/state/files/highlight-file.ts";

test("파일 확장자에서 highlight.js 언어 이름을 정확히 판별한다", () => {
  assert.equal(detectFileLanguage("crates/snap-core/src/lib.rs"), "rust");
  assert.equal(detectFileLanguage("ui/src/app.tsx"), "typescript");
  assert.equal(detectFileLanguage("README"), undefined);
});

test("highlightFileLines는 줄 단위로 강조하고 HTML 특수문자를 이스케이프한다", () => {
  const lines = highlightFileLines("const a = '<script>alert(1)</script>';\nconst b = 2;", "a.ts");
  assert.equal(lines.length, 2);
  assert.equal(lines.join("\n").includes("<script>"), false);
});
