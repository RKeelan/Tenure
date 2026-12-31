/** Draws a town in a worker, so that the page stays responsive. */
import { LoadingError } from "./loading";
import { unpack, type Message, type Reply, type Texts } from "./wasm-town";

/** The address of the worker, which the build fills in */
declare const TOWN_WORKER: string;

/** Draw the town in the texts of its two files. */
export async function generate(texts: Texts) {
  const worker = new Worker(TOWN_WORKER, { type: "module" });
  const reply = await new Promise<Reply>((resolve, reject) => {
    const send = () => {
      // The texts are copied, which can take more memory than there is.
      try {
        worker.postMessage(texts);
      } catch (error) {
        reject(error);
      }
    };
    worker.onmessage = ({ data }: { data: Message }) => {
      if ("ready" in data) send();
      else if (!("details" in data)) resolve(data);
      else if (data.failed)
        reject(new LoadingError(data.failed, { cause: data.details }));
      else reject(Error(data.details));
    };
    // The browser gives no message if it can't load the worker itself.
    worker.onerror = ({ message }) =>
      reject(Error(message ?? `${TOWN_WORKER} failed to load`));
    worker.onmessageerror = () => reject(Error("Invalid town geometry"));
  }).finally(() => worker.terminate());
  return unpack(reply);
}
