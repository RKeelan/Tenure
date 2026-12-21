import {
  generateBuilding,
  type Batch,
  type Detail,
  type Mesh,
  type Vector,
  type Instance,
} from "./buildings";
import { locateWorks, type Positioned, type Package, type Town } from "./town";

export type Placement = {
  part: Positioned & Pick<Instance["part"], "opening">;
  mesh: Mesh;
  reveal?: Instance["reveal"];
};
export interface VertexData {
  position: number[];
  normal: number[];
  uv: number[];
  colour: number[];
  index: number[];
  band?: number[];
  opening?: number[];
  lining?: number[];
}
export function empty(): VertexData {
  return { position: [], normal: [], uv: [], colour: [], index: [] };
}

function attributes(
  out: VertexData,
  count: number,
  band?: number[],
  opening?: number[],
  lining?: number[],
) {
  const n = out.position.length / 3;
  for (const [key, src, size] of [
    ["band", band, 3],
    ["opening", opening, 4],
    ["lining", lining, 3],
  ] as const) {
    if (src) out[key] ??= Array(n * size).fill(0);
    const dst = out[key];
    if (dst) for (let i = 0; i < count * size; i++) dst.push(src?.[i] ?? 0);
  }
}
export function append(out: VertexData, b: Batch, [x, y, z]: Vector) {
  const base = out.position.length / 3;
  attributes(out, b.position.length / 3, b.band, b.opening, b.lining);
  for (let i = 0; i < b.position.length; i += 3) {
    out.position.push(
      x + (b.position[i] ?? 0),
      z + (b.position[i + 2] ?? 0),
      -y - (b.position[i + 1] ?? 0),
    );
    out.normal.push(
      b.normal[i] ?? 0,
      b.normal[i + 2] ?? 0,
      -(b.normal[i + 1] ?? 0),
    );
  }
  for (const c of b.tint) out.colour.push(c);
  for (const uv of b.uv) out.uv.push(uv);
  for (const index of b.indices) out.index.push(base + index);
}

export function appendMesh(
  out: VertexData,
  b: VertexData,
  { part, mesh, reveal }: Placement,
) {
  const [east, north, up] = part.position,
    [a, d] = part.axis,
    [sx, sy, sz] = part.scale;
  const base = out.position.length / 3;
  const count = b.position.length / 3;
  if (reveal && part.opening) {
    const o = part.opening,
      opening: number[] = [],
      lining: number[] = [];
    for (let i = 0; i < b.position.length; i += 3) {
      opening.push(
        0.5 + (sx * (b.position[i] ?? 0)) / o.width,
        (sy * (b.position[i + 1] ?? 0)) / (o.head - o.sill),
        ...reveal.depth,
      );
      lining.push(...reveal.lining);
    }
    attributes(out, count, undefined, opening, lining);
  } else attributes(out, count);
  for (let i = 0; i < b.position.length; i += 3) {
    const x = sx * (b.position[i] ?? 0),
      y = sy * (b.position[i + 1] ?? 0),
      z = sz * (b.position[i + 2] ?? 0);
    out.position.push(east + a * x + d * z, up + y, -north - d * x + a * z);
    const nx = (b.normal[i] ?? 0) / sx,
      ny = (b.normal[i + 1] ?? 0) / sy,
      nz = (b.normal[i + 2] ?? 0) / sz;
    const length = Math.hypot(nx, ny, nz);
    out.normal.push(
      (a * nx + d * nz) / length,
      ny / length,
      (a * nz - d * nx) / length,
    );
  }
  for (const c of b.colour) out.colour.push(c * mesh.colourScale);
  for (const value of b.uv) out.uv.push(value);
  for (const index of b.index) out.index.push(base + index);
}

// The crossing survey gives the bank crests. Slope down to the
// waterline, leaving the middle of each arch open. The last quarter
// of the water sheet contains foam for the mill wheel.
export function river(
  water: VertexData,
  ground: VertexData,
  ring: [number, number][],
  level: number,
) {
  const a = ring[0],
    b = ring[2];
  if (!a || !b) throw Error("Missing river corners");
  const [west, south] = a,
    [east, north] = b;
  for (const side of [-1, 1]) {
    const crest = side === 1 ? north : south;
    const start = ground.position.length / 3;
    const n = Math.hypot(level, 4);
    for (const x of [west, east]) {
      for (const k of [0, 1]) {
        const y = crest - side * k * 4;
        ground.position.push(x, k ? level : -0.04, -y);
        ground.normal.push(0, 4 / n, (-side * level) / n);
        ground.uv.push(x / 48, y / 48);
        ground.colour.push(...(k ? [0.39, 0.3, 0.22] : [1, 1, 1]));
      }
    }
    const [p, q, r, s]: [number, number, number, number] =
      side === 1 ? [0, 1, 2, 3] : [1, 0, 3, 2];
    for (const i of [p, q, r, q, s, r]) ground.index.push(start + i);
  }
  const start = water.position.length / 3;
  const strips = Math.ceil((north - south) / 3);
  for (let i = 0; i <= strips; i++) {
    const y = south + ((north - south) * i) / strips;
    for (const x of [west, east]) {
      water.position.push(x, level, -y);
      water.normal.push(0, 1, 0);
      water.colour.push(0.75, 0.92, 1);
      water.uv.push(x / 4 + y / 12, i % 2 ? 0.59 : 0.12);
    }
    const p = start + 2 * i;
    if (i) water.index.push(p - 2, p - 1, p, p, p - 1, p + 1);
  }
}

export function drawTown(pkg: Package, town: Town, detail: Detail) {
  const { covers, placements, reserved, failures } = locateWorks(
    pkg,
    town,
    detail,
  );
  const buffers = new Map<string, VertexData>();
  function buffer(surface: string) {
    const out = buffers.get(surface) ?? empty();
    buffers.set(surface, out);
    return out;
  }
  for (const { ring, surface, height } of covers) {
    if (surface === "water") {
      river(buffer(surface), buffer("ground"), ring, height);
      continue;
    }
    const out = buffer(surface),
      base = out.position.length / 3;
    const [u, v] = pkg.materials.surfaces[surface]?.repeat ?? [1, 1];
    for (const [x, y] of ring) {
      out.position.push(x, height, -y);
      out.normal.push(0, 1, 0);
      out.colour.push(1, 1, 1);
      out.uv.push(x / u, y / v);
    }
    // The fixture's cover polygons are convex.
    for (let i = 2; i < ring.length; i++)
      out.index.push(base, base + i - 1, base + i);
  }
  const instances: Placement[] = [...placements];
  for (const site of town.sites) {
    if (reserved.has(site.id)) continue;
    const result = generateBuilding(pkg, site);
    if (result.mode !== "planned") failures.push(site.id);
    const drawing = result[detail];
    if (!drawing) continue;
    for (const b of drawing.batches)
      append(buffer(b.surface), b, drawing.origin);
    for (const instance of drawing.instances) instances.push(instance);
  }
  return { buffers, instances, failures };
}
