import { expect, test } from "bun:test";
import { join } from "node:path";
import { cache } from "./build-paths";
import { pack, unpack, type Drawing } from "./wasm-town";

const module = join(cache, "tenure_town_wasm");
const recordings = "../../crates/tenure-town/tests/recordings/towns.json";
const built = await Bun.file(`${module}_bg.wasm`).exists();
if (!built && process.env.TENURE_WASM) throw Error("Run `bun run build` first");

const numbers = (...list: number[]) => new Float64Array(list),
  narrow = (...list: number[]) => new Float32Array(list);

test("a drawing takes the form of what drawTown returns", () => {
  const freed: string[] = [];
  const lists = (surface: string, start: number, extra: number[]) => ({
    surface: () => surface,
    position: () => narrow(start, 1, 2),
    normal: () => narrow(0, 1, 0),
    uv: () => narrow(3, 4),
    colour: () => narrow(5, 6, 7),
    band: () => narrow(...extra),
    opening: () => narrow(),
    lining: () => narrow(),
    index: () => new Uint32Array([0, 0, 0]),
    spans: () => new Uint32Array(extra.length ? [0, 3, 1, 0, 3, 6, 1, 1] : []),
    free: () => freed.push(surface),
  });
  const mesh = {
    path: "arch.glb",
    triangles: 4,
    bindings: { wood: "oak" },
    colourScale: 1.5,
    attributes: [],
  };
  const { reply, transfer } = pack({
    faces: () => [lists("earth", 0, []), lists("oak", 9, [8, 8, 8])],
    meshes: () => JSON.stringify([{ ...mesh, path: "well.glb" }, mesh]),
    placements: () =>
      numbers(
        ...[1, 2, 3, 0, 1, 4, 5, 6, 1, 1, 0, 1, 0.9, 1.3, 1, 7, 8, 0.1, 0.2],
        0.3,
        ...[1, 2, 3, 0, 1, 4, 5, 6, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        ...[1, 2, 3, 0, 1, 4, 5, 6, 0, -1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
      ),
    failures: () => ["shed"],
    subjects: () =>
      numbers(0, 1, 2, 3, 4, 5, 6, -1, Infinity, 1, 2, -Infinity, 4, 5, 6, 0),
    markets: () => ["fair"],
    free: () => freed.push("drawing"),
  });
  expect(freed).toEqual(["earth", "oak", "drawing"]);
  // Seven lists of numbers, the index and the spans for each surface, then two more
  expect(transfer).toHaveLength(20);
  const part = {
    position: [1, 2, 3] as [number, number, number],
    axis: [0, 1] as [number, number],
    scale: [4, 5, 6] as [number, number, number],
  };
  const drawn = unpack(structuredClone(reply, { transfer }));
  const faces = {
    normal: narrow(0, 1, 0),
    uv: narrow(3, 4),
    colour: narrow(5, 6, 7),
    index: new Uint32Array([0, 0, 0]),
  };
  expect([...drawn.buffers]).toEqual([
    ["earth", { ...faces, position: narrow(0, 1, 2) }],
    [
      "oak",
      {
        ...faces,
        position: narrow(9, 1, 2),
        band: narrow(8, 8, 8),
        spans: [
          { start: 0, end: 3, subject: 1, detail: "near" },
          { start: 3, end: 6, subject: 1, detail: "middle" },
        ],
      },
    ],
  ]);
  const well = { ...mesh, path: "well.glb" };
  expect(drawn.instances).toEqual([
    {
      mesh,
      part: { ...part, opening: { width: 0.9, sill: 0, head: 1.3 } },
      reveal: { depth: [7, 8], lining: [0.1, 0.2, 0.3] },
      selection: { subject: 1, detail: "near" },
    },
    { mesh: well, part, selection: { subject: 0, detail: "middle" } },
    { mesh: well, part },
  ]);
  expect(drawn.failures).toEqual(["shed"]);
  expect(drawn.subjects).toEqual([
    { min: [0, 1, 2], max: [3, 4, 5], height: 6 },
    {
      min: [Infinity, 1, 2],
      max: [-Infinity, 4, 5],
      height: 6,
      market: "fair",
    },
  ]);
});

// The recordings are of `drawTown` in Node 22.22. Bun's arithmetic can differ
// in the last bit.
test.skipIf(!built)("the module draws what was recorded", async () => {
  const { json } = await import("./buildings/record-json");
  const { drawing } = await import("./record-drawn");
  const { default: init, Drawing } = await import(`${module}.js`);
  await init({
    module_or_path: await Bun.file(`${module}_bg.wasm`).arrayBuffer(),
  });
  const { packages, towns, cases } = await Bun.file(
    join(import.meta.dir, recordings),
  ).json();
  // The module gives the buffers in 32 bits.
  const single = ({ buffers, ...rest }: ReturnType<typeof drawing>) => ({
    ...rest,
    buffers: buffers.map(({ hash: _, ...b }) => b),
  });
  let failures = 0,
    drawings = 0;
  const recorded = new Set<string>();
  for (const { package: p, town: t, detail, result, error } of cases) {
    recorded.add(`${p}, ${t}`);
    if (detail) continue;
    const draw = (): Drawing => new Drawing(json(packages[p]), json(towns[t]));
    if (error) {
      failures++;
      expect(draw).toThrow(error);
      continue;
    }
    const { reply, transfer } = pack(draw());
    const drawn = unpack(structuredClone(reply, { transfer }));
    expect(single(drawing(drawn))).toEqual(single(result));
    drawings++;
  }
  // Each town is recorded once at both levels of detail.
  expect(failures).toBeGreaterThan(0);
  expect(drawings).toBe(recorded.size - failures);
});
