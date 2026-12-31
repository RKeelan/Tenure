import { Vector3 } from "three";
import {
  generateBuilding,
  type Batch,
  type Detail,
  type Mesh,
  type Point,
  type Vector,
  type Instance,
} from "./buildings";
import type { Subject, Span } from "./detail";
import {
  area,
  at,
  clip,
  cut,
  dot,
  triangles,
  convex,
  length,
  sub,
  unit,
  move,
} from "./buildings/geometry";
import { grade, openBanks, yielding, type Channel } from "./ground";
import {
  envelope,
  locateWorks,
  type Positioned,
  type Package,
  type Town,
} from "./town";

export type Placement = {
  part: Positioned & {
    opening?: Pick<
      NonNullable<Instance["part"]["opening"]>,
      "width" | "sill" | "head"
    >;
  };
  mesh: Mesh;
  selection?: Pick<Span, "subject" | "detail">;
  reveal?: Instance["reveal"];
};
export interface VertexData {
  position: number[];
  normal: number[];
  uv: number[];
  colour: number[];
  index: number[];
  spans?: Span[];
  band?: number[];
  opening?: number[];
  lining?: number[];
}
/** Finished vertices, as lists or typed arrays */
export type Faces = Pick<VertexData, "spans"> & {
  [K in keyof Omit<VertexData, "spans">]: ArrayLike<number>;
};
/** What a town is drawn from, apart from the models of its meshes */
export interface Drawn {
  buffers: Map<string, Faces>;
  instances: Placement[];
  failures: string[];
  subjects: Subject[];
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
  { part, mesh, reveal, selection }: Placement,
) {
  if (selection) recordSpan(out, b.index.length, selection);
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

// The crossing survey gives the bank crests. Slope down to the waterline,
// leaving the middle of each arch open. The last quarter of the water sheet
// contains foam for the mill wheel.
export function river(
  water: VertexData,
  ground: VertexData,
  channel: Channel,
  channels: Channel[] = [channel],
) {
  const { level, ring } = channel;
  const fall = grade - level;
  const others = channels.filter((c) => c !== channel);
  for (const bank of openBanks(channel, others)) {
    const { side, normal, run } = bank,
      n = Math.hypot(fall, run);
    for (const piece of bank.pieces) {
      const base = ground.position.length / 3;
      for (const p of piece) {
        const k = bank.fall(p);
        ground.position.push(p[0], bank.height(p), -p[1]);
        ground.normal.push(
          (-side * normal[0] * fall) / n,
          run / n,
          (side * normal[1] * fall) / n,
        );
        ground.uv.push(p[0] / 48, p[1] / 48);
        ground.colour.push(1 - 0.61 * k, 1 - 0.7 * k, 1 - 0.78 * k);
      }
      for (let i = 2; i < piece.length; i++)
        ground.index.push(base, base + i - 1, base + i);
    }
  }
  const [a, b, , d] = ring;
  if (!a || !b || !d) throw Error("Missing river corners");
  const across = sub(d, a),
    width = length(across),
    normal = unit(across);
  const sheets = yielding(channel, channels);
  const strips = Math.ceil(width / 3);
  for (let i = 0; i < strips; i++) {
    const near = move(a, across, i / strips),
      far = move(a, across, (i + 1) / strips);
    let pieces: Point[][] = [
      [
        near,
        move(b, across, i / strips),
        move(b, across, (i + 1) / strips),
        far,
      ],
    ];
    for (const sheet of sheets) pieces = cut(pieces, sheet);
    for (const piece of pieces) {
      const base = water.position.length / 3;
      for (const p of piece) {
        const k = (dot(sub(p, near), normal) * strips) / width;
        ripple(water, p, level, i % 2 ? 1 - k : k);
      }
      for (let j = 2; j < piece.length; j++)
        water.index.push(base, base + j - 1, base + j);
    }
  }
}

function ripple(out: VertexData, [x, y]: Point, level: number, k: number) {
  out.position.push(x, level, -y);
  out.normal.push(0, 1, 0);
  out.colour.push(0.75, 0.92, 1);
  out.uv.push(x / 4 + y / 12, k ? 0.12 + 0.47 * k : 0.12);
}

// Fill any outline with flat water. Bands 3 m wide keep the texture clear
// of the foam.
export function pool(water: VertexData, ring: Point[], level: number) {
  for (const t of triangles(ring)) {
    const triangle = area(t) < 0 ? t.reverse() : t;
    const y = triangle.map((p) => p[1]);
    for (let i = Math.floor(Math.min(...y) / 3); 3 * i < Math.max(...y); i++) {
      const band = clip(
        clip(triangle, (p) => p[1] - 3 * i),
        (p) => 3 * (i + 1) - p[1],
      );
      const base = water.position.length / 3;
      for (const p of band) {
        const k = Math.max(0, Math.min(1, p[1] / 3 - i));
        ripple(water, p, level, i % 2 ? 1 - k : k);
      }
      for (let j = 2; j < band.length; j++)
        water.index.push(base, base + j - 1, base + j);
    }
  }
}

function recordSpan(
  out: VertexData,
  count: number,
  selection: Pick<Span, "subject" | "detail">,
) {
  const start = out.index.length;
  out.spans ??= [];
  out.spans.push({ start, end: start + count, ...selection });
}

export function drawTown(pkg: Package, town: Town, detail?: Detail) {
  const subjects: Subject[] = [];
  const levels: Detail[] = detail ? [detail] : ["middle", "near"];
  const { covers, placements, reserved, failures } = locateWorks(
    pkg,
    town,
    detail ?? "middle",
  );
  const buffers = new Map<string, VertexData>();
  function buffer(surface: string) {
    const out = buffers.get(surface) ?? empty();
    buffers.set(surface, out);
    return out;
  }
  const rivers = covers.flatMap(({ banks, ring, height }) =>
    banks ? [{ ring, level: height }] : [],
  );
  for (const { ring, surface, height, banks } of covers) {
    if (banks) {
      const channel = rivers.find((r) => r.ring === ring);
      if (channel) river(buffer(surface), buffer("ground"), channel, rivers);
      continue;
    }
    if (surface === "water") {
      pool(buffer(surface), ring, height);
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
    if (convex(ring)) {
      for (let i = 2; i < ring.length; i++)
        out.index.push(base, base + i - 1, base + i);
    } else
      for (const triangle of triangles(ring))
        for (const point of triangle)
          out.index.push(base + ring.indexOf(point));
  }
  for (const { surface, a, b } of town.terrain ?? [])
    terrainStrip(
      buffer(surface),
      a,
      b,
      surface === "water",
      pkg.materials.surfaces[surface]?.repeat,
    );
  const instances: Placement[] = [];
  const near = detail ? undefined : locateWorks(pkg, town, "near").placements;
  for (const [i, { bounds, mesh, part }] of placements.entries()) {
    if (!near) instances.push({ mesh, part });
    else {
      const other = near[i];
      if (!other) throw Error("Missing near drawing");
      const subject = subjects.push(bounds) - 1;
      instances.push(
        { mesh, part, selection: { subject, detail: "middle" } },
        { mesh: other.mesh, part, selection: { subject, detail: "near" } },
      );
    }
  }
  for (const site of town.sites) {
    if (reserved.has(site.id)) continue;
    const result = generateBuilding(pkg, site, town.finishes);
    if (result.mode !== "planned" && !town.plain?.includes(site.kind))
      failures.push(site.id);
    const subject = subjects.push(envelope([site])) - 1;
    for (const level of levels) {
      const drawing = result[level];
      if (!drawing) continue;
      const selection = detail ? undefined : { subject, detail: level };
      for (const b of drawing.batches) {
        const out = buffer(b.surface);
        if (selection) recordSpan(out, b.indices.length, selection);
        append(out, b, drawing.origin);
      }
      for (const instance of drawing.instances)
        instances.push({ ...instance, selection });
    }
  }
  return { buffers, instances, failures, subjects };
}

// Each pair of profiles describes a strip. Split twisted quads into
// triangles so banks, ramps and retaining faces have their own normals.
export function terrainStrip(
  out: VertexData,
  a: Vector[],
  b: Vector[],
  water: boolean,
  [du, dv]: [number, number] = [24, 24],
) {
  if (a.length !== b.length) throw Error("Mismatched terrain profiles");
  for (let i = 1; i < a.length; i++) {
    const p = at(a, i - 1),
      q = at(b, i - 1),
      r = at(a, i),
      s = at(b, i);
    for (const tri of [
      [p, q, r],
      [r, q, s],
    ]) {
      const [v, w, u] = tri.map(([x, y, z]) => new Vector3(x, z, -y));
      if (!v || !w || !u) continue;
      const normal = w.sub(v).cross(u.sub(v)).normalize();
      const base = out.position.length / 3;
      for (const point of tri) {
        const [x, y, z] = point;
        out.position.push(x, z, -y);
        out.normal.push(...normal.toArray());
        if (water) {
          out.uv.push(
            x / 4 + y / 12,
            (point === p || point === q ? i - 1 : i) % 2 ? 0.59 : 0.12,
          );
          out.colour.push(0.75, 0.92, 1);
        } else {
          out.uv.push(
            (x + (Math.abs(normal.x) > 0.7 ? y : 0)) / du,
            (y + z) / dv,
          );
          const shade = Math.max(0.35, normal.y);
          out.colour.push(shade, shade, shade);
        }
      }
      out.index.push(base, base + 1, base + 2);
    }
  }
}
