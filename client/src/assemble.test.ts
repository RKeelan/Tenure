import { expect, test } from "bun:test";
import type { BufferGeometry } from "three";
import { assemble } from "./assemble";
import type { Mesh } from "./buildings";
import { appendMesh, empty, type Placement, type VertexData } from "./geometry";

function bytes(g: BufferGeometry) {
  const list = (name: string) => g.getAttribute(name).array;
  return {
    position: list("position"),
    normal: list("normal"),
    uv: list("uv"),
    colour: list("color"),
    band: list("band"),
    opening: list("opening"),
    lining: list("lining"),
    index: g.index?.array,
  };
}
/** Lists as the graphics card gets them, with zeros for those that are absent */
function narrow(b: VertexData) {
  const corners = b.position.length / 3;
  const list = (size: number, values?: number[]) =>
    values ? new Float32Array(values) : new Float32Array(corners * size);
  const wide = b.index.some((corner) => corner >= 65535);
  return {
    position: list(3, b.position),
    normal: list(3, b.normal),
    uv: list(2, b.uv),
    colour: list(3, b.colour),
    band: list(3, b.band),
    opening: list(4, b.opening),
    lining: list(3, b.lining),
    index: wide ? new Uint32Array(b.index) : new Uint16Array(b.index),
  };
}
/** A strip of triangles whose numbers don't fit in 32 bits */
function strip(corners: number, extra: Partial<VertexData> = {}): VertexData {
  const list = (size: number, step: number) =>
    Array.from({ length: corners * size }, (_, i) => i * step + 0.1);
  return {
    position: list(3, 0.7),
    normal: list(3, 0.3),
    uv: list(2, 0.9),
    colour: list(3, 0.01),
    index: Array.from({ length: corners - 2 }, (_, i) => [
      i,
      i + 1,
      i + 2,
    ]).flat(),
    ...extra,
  };
}
const model: Mesh = {
  path: "arch.glb",
  triangles: 1,
  bindings: { stone: "stone", glass: "glass" },
  colourScale: 1.1,
  attributes: [],
};
const placement = (x: number, subject: number): Placement => ({
  part: { position: [x, 3, 1], axis: [0.6, 0.8], scale: [1, 2, 3] },
  mesh: model,
  selection: { subject, detail: "near" },
});
const set: Placement = {
  ...placement(9, 2),
  part: {
    position: [9, 3, 1],
    axis: [1, 0],
    scale: [1, 1, 1],
    opening: { width: 0.9, sill: 1, head: 2.3 },
  },
  reveal: { depth: [0.1, 0.2], lining: [0.3, 0.4, 0.5] },
};

test("meshes come after the faces in their surface", () => {
  const spans = [
    { start: 3, end: 6, subject: 0, detail: "near" as const },
    { start: 6, end: 9, subject: 0, detail: "middle" as const },
  ];
  const band = Array.from({ length: 18 }, (_, i) => i / 7);
  const mesh = strip(3);
  for (const faces of [
    strip(6, { band, spans }),
    strip(6),
    empty(),
    // One more mesh takes its last corner to 65,535, which needs 32 bits.
    strip(65533),
    // These need 32 bits without a mesh.
    strip(65536),
  ])
    for (const instances of [
      [placement(1, 0), placement(2, 1)],
      [placement(1, 0), set],
      [set],
      [],
    ]) {
      const joined = structuredClone(faces);
      for (const instance of instances) appendMesh(joined, mesh, instance);
      const typed = {
        ...faces,
        position: new Float64Array(faces.position),
        index: new Uint32Array(faces.index),
      };
      const drawn = assemble(
        new Map([["stone", typed]]),
        instances,
        new Map([["arch.glb", [{ material: "stone", vertices: mesh }]]]),
      ).get("stone");
      if (!drawn) throw Error("Missing surface");
      expect(bytes(drawn.geometry)).toEqual(narrow(joined));
      expect(drawn.spans).toEqual(joined.spans);
    }
});

test("a surface with only meshes is drawn after the others", () => {
  const vertices = strip(3);
  const drawn = assemble(
    new Map([["stone", strip(3)]]),
    [placement(1, 0)],
    new Map([["arch.glb", [{ material: "glass", vertices }]]]),
  );
  expect([...drawn.keys()]).toEqual(["stone", "glass"]);
  expect(drawn.get("glass")?.geometry.index?.count).toBe(3);
  expect(() => assemble(new Map(), [placement(1, 0)], new Map())).toThrow(
    "Missing model arch.glb",
  );
});
