import { describe, it } from "node:test";
import assert from "node:assert/strict";
import { filterSessions } from "../src/state/session/session-filter.ts";

describe("ux-parity T4: session search and status filter", () => {
  const ids = ["s1", "s2", "s3"];
  const labels: Record<string, string> = {
    s1: "버그 수정",
    s2: "UI 리팩터링",
    s3: "배포 확인",
  };
  const statuses: Record<string, string> = {
    s1: "running",
    s2: "waiting_approval",
    s3: "idle",
  };
  const pinned = ["s3"];

  it("filters by query against label or id", () => {
    const res = filterSessions(ids, "리팩터", "all", (id) => labels[id], (id) => statuses[id], pinned);
    assert.deepEqual(res, ["s2"]);
  });

  it("filters by pinned, running, and waiting status", () => {
    assert.deepEqual(
      filterSessions(ids, "", "pinned", (id) => labels[id], (id) => statuses[id], pinned),
      ["s3"],
    );
    assert.deepEqual(
      filterSessions(ids, "", "running", (id) => labels[id], (id) => statuses[id], pinned),
      ["s1"],
    );
    assert.deepEqual(
      filterSessions(ids, "", "waiting", (id) => labels[id], (id) => statuses[id], pinned),
      ["s2"],
    );
  });
});
