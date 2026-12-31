import load, { Drawing } from "tenure-town-wasm";
import { download, LoadingError } from "./loading";
import { pack, type Message, type Texts } from "./wasm-town";

const post = (message: Message, transfer: ArrayBuffer[] = []) =>
  self.postMessage(message, { transfer });

async function start() {
  if (typeof WebAssembly === "undefined")
    throw new LoadingError("browser not supported");
  // The build puts the module beside the worker.
  const address = new URL("./tenure_town_wasm_bg.wasm", self.location.href);
  const file = await download(address);
  try {
    await load({ module_or_path: file });
  } catch (cause) {
    if (
      cause instanceof WebAssembly.CompileError ||
      cause instanceof WebAssembly.LinkError
    )
      throw new LoadingError("corrupted file or unsupported browser", {
        cause,
      });
    throw cause;
  }
}
start().then(
  () => {
    // An error in here has to be thrown, and not in a promise, to reach the
    // page's `onerror`.
    self.onmessage = ({ data }: { data: Texts }) => {
      const { reply, transfer } = pack(new Drawing(data.pkg, data.town));
      post(reply, transfer);
    };
    post({ ready: true });
  },
  (error: Error) =>
    post({
      failed: error instanceof LoadingError ? error.message : undefined,
      details: String(error.cause ?? error),
    }),
);
