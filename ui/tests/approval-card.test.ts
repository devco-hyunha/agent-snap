// 승인 카드 순수 로직 시험. kind 판별, 로케일 라벨 분기, 포커스 트랩·Esc 동작을 검증.
import { test } from "node:test";
import assert from "node:assert/strict";
import { KO } from "../src/constants/locale/ko/index.ts";
import { EN } from "../src/constants/locale/en/index.ts";
import {
  approvalKindLabels,
  approvalKindOf,
  decideApprovalKeyAction,
  nextFocusIndex,
} from "../src/state/chat/approval-card-logic.ts";

test("설명 문구에서 정본 승인 kind를 판별한다", () => {
  assert.equal(approvalKindOf("command-run: cargo test"), "command-run");
  assert.equal(approvalKindOf("file-write: src/main.rs"), "file-write");
  assert.equal(approvalKindOf("file-edit: src/lib.rs"), "file-edit");
  assert.equal(approvalKindOf("알 수 없는 작업"), "command-run");
});

test("ko·en 로케일에서 kind별 제목과 배지를 분기한다", () => {
  const cases: Array<[string, string, string, string, string]> = [
    ["command-run", KO.APPROVAL_KIND_COMMAND, KO.APPROVAL_BADGE_COMMAND, EN.APPROVAL_KIND_COMMAND, EN.APPROVAL_BADGE_COMMAND],
    ["file-write", KO.APPROVAL_KIND_WRITE, KO.APPROVAL_BADGE_WRITE, EN.APPROVAL_KIND_WRITE, EN.APPROVAL_BADGE_WRITE],
    ["file-edit", KO.APPROVAL_KIND_EDIT, KO.APPROVAL_BADGE_EDIT, EN.APPROVAL_KIND_EDIT, EN.APPROVAL_BADGE_EDIT],
    ["unknown", KO.APPROVAL_KIND_DEFAULT, KO.APPROVAL_BADGE_DEFAULT, EN.APPROVAL_KIND_DEFAULT, EN.APPROVAL_BADGE_DEFAULT],
  ];
  for (const [kind, koTitle, koBadge, enTitle, enBadge] of cases) {
    const ko = approvalKindLabels(kind, KO);
    const en = approvalKindLabels(kind, EN);
    assert.equal(ko.title, koTitle, `ko title ${kind}`);
    assert.equal(ko.badge, koBadge, `ko badge ${kind}`);
    assert.equal(en.title, enTitle, `en title ${kind}`);
    assert.equal(en.badge, enBadge, `en badge ${kind}`);
  }
});

test("Tab과 Shift+Tab이 카드 내부 포커스 인덱스를 양끝에서 순환한다", () => {
  assert.equal(nextFocusIndex(-1, 2, false), 0);
  assert.equal(nextFocusIndex(-1, 2, true), 1);
  assert.equal(nextFocusIndex(0, 2, false), 1);
  assert.equal(nextFocusIndex(1, 2, false), 0);
  assert.equal(nextFocusIndex(0, 2, true), 1);
  assert.equal(nextFocusIndex(1, 2, true), 0);
  assert.equal(nextFocusIndex(0, 0, false), -1);
});

test("대기 상태에서만 Escape 거부·Tab 순환 동작을 돌려준다", () => {
  assert.equal(decideApprovalKeyAction("Escape", "pending", false), "reject");
  assert.equal(decideApprovalKeyAction("Tab", "pending", false), "trap-next");
  assert.equal(decideApprovalKeyAction("Tab", "pending", true), "trap-prev");
  assert.equal(decideApprovalKeyAction("Enter", "pending", false), "none");
  assert.equal(decideApprovalKeyAction("Escape", "approved", false), "none");
  assert.equal(decideApprovalKeyAction("Tab", "denied", true), "none");
});
