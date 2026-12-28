// 브라우저 탭 표시 판정 시험. 주소 정규화와 표시 모양 고르기를 확인한다.
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  normalizeBrowserAddress,
  resolveBrowserView,
} from "../src/components/browser/browser-view.ts";

test("정규화: 스킴 없는 주소는 https로 붙이고 빈 입력은 그대로 둔다", () => {
  assert.equal(normalizeBrowserAddress("example.com"), "https://example.com");
  assert.equal(normalizeBrowserAddress("  http://localhost:3000  "), "http://localhost:3000");
  assert.equal(normalizeBrowserAddress("   "), "");
});

test("표시 판정: 주소가 없으면 empty, 로드 상한 초과면 blocked, 그 외는 shown", () => {
  assert.equal(resolveBrowserView("", "idle"), "empty");
  assert.equal(resolveBrowserView("  ", "loading"), "empty");
  assert.equal(resolveBrowserView("example.com", "timeout"), "blocked");
  assert.equal(resolveBrowserView("example.com", "loading"), "shown");
  assert.equal(resolveBrowserView("example.com", "loaded"), "shown");
});