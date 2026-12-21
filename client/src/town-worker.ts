import { drawTown } from "./geometry";
import type { Package, Town } from "./town";
import type { Detail } from "./buildings";

self.onmessage = ({
  data,
}: {
  data: { pkg: Package; town: Town; detail: Detail };
}) => {
  const { pkg, town, detail } = data;
  const drawing = drawTown(pkg, town, detail);
  self.postMessage(drawing);
};
