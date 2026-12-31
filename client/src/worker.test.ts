import { afterEach, expect, jest, spyOn, test } from "bun:test";
import type { Package, Town } from "./town";
import type { Message, Reply } from "./wasm-town";
import { generate } from "./worker";

const pkg = { id: "village" } as Package,
  town = { city: "hamlet" } as Town,
  texts = { pkg: "package", town: "town" };
const drawn = { buffers: new Map(), instances: [], failures: [], subjects: [] };
const reply: Reply = {
  faces: [],
  meshes: "[]",
  placements: new Float64Array(),
  failures: ["shed"],
  subjects: new Float64Array(),
  markets: [],
};
type Answer = { data: unknown } | { message?: string };
/**
 * Stands for the browser's workers. The one with the module gives the first
 * answer when it starts, and the second when it is asked for a town.
 */
function workers(start?: Answer, town?: Answer) {
  const log: string[] = [];
  class Fake {
    onmessage = (_: Answer) => {};
    onerror = (_: Answer) => {};
    name: string;
    constructor(name: string) {
      this.name = name;
      log.push(name);
      if (name === "./wasm-worker.js") this.give(start);
    }
    give(answer?: Answer) {
      if (!answer) return;
      queueMicrotask(() =>
        "data" in answer ? this.onmessage(answer) : this.onerror(answer),
      );
    }
    postMessage(data: unknown) {
      log.push(JSON.stringify(data));
      this.give(this.name === "./wasm-worker.js" ? town : { data: drawn });
    }
    terminate() {
      log.push("end");
    }
  }
  globalThis.Worker = Fake as unknown as typeof Worker;
  return log;
}
const { Worker: original } = globalThis;
afterEach(() => {
  globalThis.Worker = original;
  jest.useRealTimers();
});
const ready: Message = { ready: true };
const typescript = ["./town-worker.js", JSON.stringify({ pkg, town }), "end"];
const wasm = ["./wasm-worker.js", JSON.stringify(texts), "end"];

test("a town is drawn in TypeScript unless the page has the texts", async () => {
  const log = workers();
  expect(await generate(pkg, town)).toEqual(drawn);
  expect(log).toEqual(typescript);
});

test("the module gets the texts once it is ready", async () => {
  const log = workers({ data: ready }, { data: reply });
  expect(await generate(pkg, town, texts)).toEqual({
    ...drawn,
    failures: ["shed"],
  });
  expect(log).toEqual(wasm);
});

test("a town is drawn in TypeScript if the module can't be loaded", async () => {
  const warn = spyOn(console, "warn").mockImplementation(() => {});
  const unavailable: Message = { unavailable: "404" };
  // The browser can't get or run the module, or the worker itself.
  for (const answer of [{ data: unavailable }, { message: undefined }]) {
    const log = workers(answer);
    expect(await generate(pkg, town, texts)).toEqual(drawn);
    expect(log).toEqual(["./wasm-worker.js", "end", ...typescript]);
  }
  expect(warn).toHaveBeenCalledTimes(2);
  warn.mockRestore();
});

test("a town is drawn in TypeScript if the module takes too long to load", async () => {
  const warn = spyOn(console, "warn").mockImplementation(() => {});
  jest.useFakeTimers();
  const log = workers();
  const drawing = generate(pkg, town, texts);
  jest.advanceTimersByTime(9_999);
  await Promise.resolve();
  expect(log).toEqual(["./wasm-worker.js"]);
  jest.advanceTimersByTime(1);
  expect(await drawing).toEqual(drawn);
  expect(log).toEqual(["./wasm-worker.js", "end", ...typescript]);
  expect(warn.mock.calls).toEqual([
    ["Drawing without WebAssembly:", "Loading timed out"],
  ]);
  warn.mockRestore();
});

test("a town can take any time to draw", async () => {
  jest.useFakeTimers();
  const log = workers({ data: ready });
  void generate(pkg, town, texts);
  await Promise.resolve();
  expect(log).toEqual(wasm.slice(0, 2));
  expect(jest.getTimerCount()).toBe(0);
});

test("an error while a town is drawn stops it", async () => {
  const message = "Uncaught Error: Missing surface gravel";
  const log = workers({ data: ready }, { message });
  await expect(generate(pkg, town, texts)).rejects.toThrow(message);
  expect(log).toEqual(wasm);
});
