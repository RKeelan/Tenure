/** Draws a town in a worker, so that the page stays responsive. */
import type { Drawn } from "./geometry";
import type { Package, Town } from "./town";
import { unpack, type Message, type Reply, type Texts } from "./wasm-town";

function inTypeScript(pkg: Package, town: Town) {
  const worker = new Worker("./town-worker.js", { type: "module" });
  return new Promise<Drawn>((resolve, reject) => {
    worker.onmessage = (e) => resolve(e.data);
    worker.onerror = (e) => reject(Error(e.message));
    worker.onmessageerror = () => reject(Error("Invalid town geometry"));
    worker.postMessage({ pkg, town });
  }).finally(() => worker.terminate());
}
/** The longest wait for the module to load, in milliseconds */
const loadingLimit = 10_000;
/** Give nothing if the browser can't load the module. */
function inWasm(texts: Texts) {
  const worker = new Worker("./wasm-worker.js", { type: "module" });
  let timer: ReturnType<typeof setTimeout> | undefined;
  return new Promise<Reply | undefined>((resolve, reject) => {
    let ready = false;
    const unavailable = (reason: string) => {
      console.warn("Drawing without WebAssembly:", reason);
      resolve(undefined);
    };
    // Drawing has no limit, because a large town can take long on a slow device.
    timer = setTimeout(() => unavailable("Loading timed out"), loadingLimit);
    worker.onmessage = ({ data }: { data: Message }) => {
      if ("unavailable" in data) unavailable(data.unavailable);
      else if ("ready" in data) {
        ready = true;
        clearTimeout(timer);
        worker.postMessage(texts);
      } else resolve(data);
    };
    worker.onerror = ({ message }) =>
      ready ? reject(Error(message)) : unavailable(message);
    worker.onmessageerror = () => reject(Error("Invalid town geometry"));
  }).finally(() => {
    clearTimeout(timer);
    worker.terminate();
  });
}
/** Draw a town in a worker, in WebAssembly if it is given the files' texts. */
export async function generate(pkg: Package, town: Town, texts?: Texts) {
  const reply = texts && (await inWasm(texts));
  return reply ? unpack(reply) : inTypeScript(pkg, town);
}
