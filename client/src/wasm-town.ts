import type { Detail, Mesh, Vector } from "./buildings";
import type { Span, Subject } from "./detail";
import type { Drawn, Faces, Placement } from "./geometry";

/** What `tenure-town-wasm` returns. A list is empty after it has been read. */
export interface Drawing {
  faces(): {
    surface(): string;
    position(): Float32Array<ArrayBuffer>;
    normal(): Float32Array<ArrayBuffer>;
    uv(): Float32Array<ArrayBuffer>;
    colour(): Float32Array<ArrayBuffer>;
    band(): Float32Array<ArrayBuffer>;
    opening(): Float32Array<ArrayBuffer>;
    lining(): Float32Array<ArrayBuffer>;
    index(): Uint32Array<ArrayBuffer>;
    spans(): Uint32Array<ArrayBuffer>;
    free(): void;
  }[];
  meshes(): string;
  placements(): Float64Array<ArrayBuffer>;
  failures(): string[];
  subjects(): Float64Array<ArrayBuffer>;
  markets(): string[];
  free(): void;
}
/** The texts of a prepared town's `package.json` and `city.json` */
export type Texts = { pkg: string; town: string };
export type Reply = ReturnType<typeof pack>["reply"];
/**
 * What the worker posts: first whether it can draw, then the town. `failed` is
 * the cause to show to the user, if it is known.
 */
export type Message =
  { ready: true } | { failed?: string; details: string } | Reply;

/**
 * Take a drawing out of WebAssembly's memory. The buffers in `transfer` can
 * go to the page without another copy.
 */
export function pack(drawing: Drawing) {
  const transfer: ArrayBuffer[] = [];
  const moved = <T extends { buffer: ArrayBuffer }>(list: T) => {
    transfer.push(list.buffer);
    return list;
  };
  const faces = drawing.faces().map((b) => {
    const lists = {
      surface: b.surface(),
      position: moved(b.position()),
      normal: moved(b.normal()),
      uv: moved(b.uv()),
      colour: moved(b.colour()),
      band: moved(b.band()),
      opening: moved(b.opening()),
      lining: moved(b.lining()),
      index: moved(b.index()),
      spans: moved(b.spans()),
    };
    b.free();
    return lists;
  });
  const reply = {
    faces,
    meshes: drawing.meshes(),
    placements: moved(drawing.placements()),
    failures: drawing.failures(),
    subjects: moved(drawing.subjects()),
    markets: drawing.markets(),
  };
  drawing.free();
  return { reply, transfer };
}

function* rows(list: Float64Array | Uint32Array, size: number) {
  for (let i = 0; i < list.length; i += size)
    yield list.subarray(i, i + size) as Iterable<number> as number[];
}
const level = (n: number): Detail => (n === 0 ? "near" : "middle");
const some = <T extends ArrayLike<number>>(list: T) =>
  list.length ? list : undefined;

/** Give a drawing the form of what `drawTown` returns. */
export function unpack(reply: Reply): Drawn {
  const buffers = new Map<string, Faces>();
  for (const { surface, band, opening, lining, spans, ...b } of reply.faces) {
    const drawn = Array.from(
      rows(spans, 4),
      ([start = 0, end = 0, subject = 0, detail = 0]): Span => ({
        start,
        end,
        subject,
        detail: level(detail),
      }),
    );
    buffers.set(surface, {
      ...b,
      band: some(band),
      opening: some(opening),
      lining: some(lining),
      spans: drawn.length ? drawn : undefined,
    });
  }
  const meshes: Mesh[] = JSON.parse(reply.meshes);
  const instances = Array.from(rows(reply.placements, 20), (row): Placement => {
    const [x = 0, y = 0, z = 0, a = 0, b = 0, u = 0, v = 0, w = 0] = row;
    const [place = 0, subject = 0, detail = 0, ...rest] = row.slice(8);
    const [opens, width = 0, head = 0, recessed, ...recess] = rest;
    const [across = 0, up = 0, red = 0, green = 0, blue = 0] = recess;
    const mesh = meshes[place];
    if (!mesh) throw Error("Missing mesh");
    return {
      mesh,
      part: {
        position: [x, y, z],
        axis: [a, b],
        scale: [u, v, w],
        // Only its width and height are kept, so it starts at 0.
        opening: opens ? { width, sill: 0, head } : undefined,
      },
      reveal: recessed
        ? { depth: [across, up], lining: [red, green, blue] }
        : undefined,
      selection: subject < 0 ? undefined : { subject, detail: level(detail) },
    };
  });
  const subjects = Array.from(rows(reply.subjects, 8), (row): Subject => {
    const [a = 0, b = 0, c = 0, d = 0, e = 0, f = 0, height = 0, group = 0] =
      row;
    const min: Vector = [a, b, c],
      max: Vector = [d, e, f];
    return { min, max, height, market: reply.markets[group] };
  });
  return { buffers, instances, failures: reply.failures, subjects };
}
