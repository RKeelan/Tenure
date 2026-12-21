import { drawTown } from "./geometry";
import type { Package, Town } from "./town";

self.onmessage = ({ data }: { data: { pkg: Package; town: Town } }) => {
  self.postMessage(drawTown(data.pkg, data.town));
};
