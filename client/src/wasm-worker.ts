import { pack, type Drawing, type Message, type Texts } from "./wasm-town";

/** The module that `bun run build:wasm` makes */
interface Module {
  default(): Promise<unknown>;
  Drawing: new (pkg: string, town: string) => Drawing;
}
const post = (message: Message, transfer: ArrayBuffer[] = []) =>
  self.postMessage(message, { transfer });

// The bundle leaves this address alone, so that it can be built without the
// module. The page draws with the other worker if the module can't be loaded.
const address = new URL("./wasm/tenure_town_wasm.js", self.location.href).href;
import(address)
  .then(async (module: Module) => {
    await module.default();
    // An error in here has to be thrown, and not in a promise, to reach the
    // page's `onerror`.
    self.onmessage = ({ data }: { data: Texts }) => {
      const { reply, transfer } = pack(new module.Drawing(data.pkg, data.town));
      post(reply, transfer);
    };
    post({ ready: true });
  })
  .catch((error: unknown) => post({ unavailable: String(error) }));
