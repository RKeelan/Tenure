import { afterEach, expect, spyOn, test } from "bun:test";
import { download, find, LoadingError } from "./loading";
import type { Message, Reply } from "./wasm-town";
import { generate } from "./worker";

const texts = { pkg: "package", town: "town" };
const reply: Reply = {
  faces: [],
  meshes: "[]",
  placements: new Float64Array(),
  failures: ["shed"],
  subjects: new Float64Array(),
  markets: [],
};
type Answer = { data: Message } | { message?: string };
/**
 * Stands for the browser's workers. One gives the first answer when it starts,
 * and the second when it is asked for a town, unless that is an error to throw.
 */
function workers(start?: Answer, town?: Answer | Error) {
  const log: string[] = [];
  class Fake {
    onmessage = (_: Answer) => {};
    onerror = (_: Answer) => {};
    constructor(name: string) {
      log.push(name);
      this.give(start);
    }
    give(answer?: Answer) {
      if (!answer) return;
      queueMicrotask(() =>
        "data" in answer ? this.onmessage(answer) : this.onerror(answer),
      );
    }
    postMessage(data: unknown) {
      log.push(JSON.stringify(data));
      if (town instanceof Error) throw town;
      this.give(town);
    }
    terminate() {
      log.push("end");
    }
  }
  Object.assign(globalThis, { Worker: Fake, TOWN_WORKER: "./worker.js" });
  return log;
}
const { Worker: original } = globalThis;
afterEach(() => {
  globalThis.Worker = original;
});
const failure = (promise: Promise<unknown>): Promise<Error> =>
  promise.then(
    () => Error("No failure"),
    (error) => error,
  );
const ready: Answer = { data: { ready: true } };
const drawn = ["./worker.js", JSON.stringify(texts), "end"];

test("the worker gets the texts once it is ready", async () => {
  const log = workers(ready, { data: reply });
  expect(await generate(texts)).toEqual({
    buffers: new Map(),
    instances: [],
    failures: ["shed"],
    subjects: [],
  });
  expect(log).toEqual(drawn);
});

test("a worker that can't load its module says why", async () => {
  const details = "tenure_town_wasm_bg.wasm (404)";
  const log = workers({ data: { failed: "file not found", details } });
  const known = await failure(generate(texts));
  expect(known).toBeInstanceOf(LoadingError);
  expect(known.message).toBe("file not found");
  expect(known.cause).toBe(details);
  expect(log).toEqual(["./worker.js", "end"]);

  workers({ data: { details: "RangeError: Out of memory" } });
  const unknown = await failure(generate(texts));
  expect(unknown).not.toBeInstanceOf(LoadingError);
  expect(unknown.message).toBe("RangeError: Out of memory");
});

test("a worker that can't be loaded is an error", async () => {
  const log = workers({ message: undefined });
  const error = await failure(generate(texts));
  expect(error.message).toBe("./worker.js failed to load");
  expect(log).toEqual(["./worker.js", "end"]);
});

test("an error while a town is drawn stops it", async () => {
  const message = "Uncaught Error: Missing surface gravel";
  const log = workers(ready, { message });
  await expect(generate(texts)).rejects.toThrow(message);
  expect(log).toEqual(drawn);
});

test("a town that can't be sent to the worker is an error", async () => {
  const log = workers(ready, new RangeError("Out of memory"));
  await expect(generate(texts)).rejects.toThrow("Out of memory");
  expect(log).toEqual(drawn);
});

test("a file that can't be loaded says why", async () => {
  const fetch = spyOn(globalThis, "fetch");
  const answer = (status: number) =>
    fetch.mockResolvedValueOnce(new Response("text", { status }));
  answer(200);
  expect(await (await download("a.json")).text()).toBe("text");
  answer(404);
  const missing = await failure(download("a.json"));
  expect(missing).toBeInstanceOf(LoadingError);
  expect([missing.message, missing.cause]).toEqual([
    "file not found",
    "a.json (404)",
  ]);
  answer(503);
  expect((await failure(download("a.json"))).message).toBe("server error");
  fetch.mockRejectedValueOnce(new TypeError("Failed to fetch"));
  const offline = await failure(download("a.json"));
  expect(offline).toBeInstanceOf(LoadingError);
  expect(offline.message).toBe("network error");
  fetch.mockRestore();
});

test("only a file that the server doesn't have is absent", async () => {
  const fetch = spyOn(globalThis, "fetch");
  const answer = (status: number, type: string) => {
    const headers = { "content-type": type };
    fetch.mockResolvedValueOnce(new Response("text", { status, headers }));
    return find("a.json");
  };
  expect(await answer(404, "text/plain")).toBeUndefined();
  expect(await answer(200, "text/html; charset=utf-8")).toBeUndefined();
  expect(await (await answer(200, "application/json"))?.text()).toBe("text");
  const failed = await failure(answer(503, "text/html"));
  expect(failed).toBeInstanceOf(LoadingError);
  expect(failed.message).toBe("server error");
  fetch.mockRestore();
});
