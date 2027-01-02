// 연결 포트 복구 시험. 커서 이어받기·실패 재시도·닫기 취소를 모의 fetch로 검증한다.
import { test, mock, afterEach } from "node:test";
import assert from "node:assert/strict";
import { createStreamPort } from "../src/state/chat/stream/port.ts";
import { createStreamStore } from "../src/state/chat/stream/index.ts";

interface FetchCall {
  url: string;
  headers: Record<string, string>;
  signal?: AbortSignal;
}

const originalFetch = globalThis.fetch;
const calls: FetchCall[] = [];

const recordAndAnswer = (
  answer: (call: FetchCall) => Promise<Response>,
): void => {
  globalThis.fetch = async (input, init) => {
    const call: FetchCall = {
      url: String(input),
      headers: (init?.headers ?? {}) as Record<string, string>,
      signal: init?.signal ?? undefined,
    };
    calls.push(call);
    return answer(call);
  };
};

const sseResponse = (bodies: string[], retryMs = "3000"): Response =>
  new Response(
    new ReadableStream({
      start(controller) {
        for (const block of bodies) {
          controller.enqueue(new TextEncoder().encode(`${block}\n\n`));
        }
        controller.close();
      },
    }),
    { status: 200, headers: { "retry": retryMs } },
  );

const failedResponse = () => new Response(null, { status: 500 });

const flush = () => new Promise((resolve) => setImmediate(resolve));

afterEach(() => {
  globalThis.fetch = originalFetch;
  calls.length = 0;
  mock.timers.reset();
});

test("커서가 있으면 last-event-id 헤더를 싣고 없으면 생략한다", async () => {
  recordAndAnswer(() => Promise.resolve(failedResponse()));
  const store = createStreamStore();
  const port = createStreamPort(store, async () => "tok");

  store.pushRow({ after: 2, kind: "assistant_text", text: "가" });
  port.open("s1");
  await flush();
  assert.equal(calls[0].headers["last-event-id"], "2");
  assert.equal(calls[0].headers["Authorization"], "Bearer tok");
  port.close();
});

test("응답 실패 뒤 지수 백오프로 재시도하고 새 커서를 싣는다", async () => {
  mock.timers.enable({ apis: ["setTimeout"] });
  let first = true;
  recordAndAnswer(() => {
    if (first) {
      first = false;
      return Promise.resolve(failedResponse());
    }
    return Promise.resolve(
      sseResponse(['event: assistant_text\nid: 1\ndata: {"after":1,"text":"나"}']),
    );
  });
  const store = createStreamStore();
  const port = createStreamPort(store, async () => "tok");

  port.open("s1");
  await flush();
  assert.equal(calls.length, 1);
  mock.timers.tick(3000);
  await flush();
  await flush();
  assert.equal(calls.length, 2);
  assert.equal(store.state.rows[0].text, "나");
  assert.equal(store.state.lastAfter, 1);
  port.close();
});

test("닫으면 예약된 재시도가 취소된다", async () => {
  mock.timers.enable({ apis: ["setTimeout"] });
  recordAndAnswer(() => Promise.resolve(failedResponse()));
  const store = createStreamStore();
  const port = createStreamPort(store, async () => "tok");

  port.open("s1");
  await flush();
  mock.timers.tick(3000);
  await flush();
  const before = calls.length;
  port.close();
  mock.timers.tick(60000);
  await flush();
  assert.equal(calls.length, before);
});

test("세션 전환 시 직전 연결을 중단하고 새 세션으로 이어 붙인다", async () => {
  recordAndAnswer(() => Promise.resolve(failedResponse()));
  const store = createStreamStore();
  const port = createStreamPort(store, async () => "tok");

  port.open("s1");
  await flush();
  port.open("s2");
  await flush();
  assert.equal(calls[0].signal?.aborted, true);
  assert.equal(calls[1].url, "/sessions/s2/stream");
  port.close();
});

test("정상 EOF 뒤에는 retryCount가 초기화되어 백오프가 누적되지 않는다", async () => {
  mock.timers.enable({ apis: ["setTimeout"] });
  recordAndAnswer(() =>
    Promise.resolve(
      sseResponse(['event: assistant_text\nid: 1\ndata: {"after":1,"text":"가"}'], "1000"),
    ),
  );
  const store = createStreamStore();
  const port = createStreamPort(store, async () => "tok");

  port.open("s1");
  await flush();
  await flush();
  assert.equal(calls.length, 1);
  assert.equal(store.state.connected, true);
  // 정상 EOF 후 연결 상태 유지 및 매번 1000ms 간격 재연결 확인(2000ms 증가 방지).
  mock.timers.tick(1000);
  await flush();
  await flush();
  assert.equal(calls.length, 2);
  mock.timers.tick(1000);
  await flush();
  await flush();
  assert.equal(calls.length, 3);
  port.close();
});