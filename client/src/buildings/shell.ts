import { type Builder, region, type Vertex, vertex } from "./drawing";
import type { Side } from "./footprint";
import {
  at,
  clip,
  cross,
  dot,
  edge,
  left,
  length,
  micro,
  move,
  on,
  sample,
  sub,
  triangles,
  unit,
} from "./geometry";
import type { Balcony, Opening } from "./openings";
import { wallPoint } from "./parts";
import {
  type Board,
  breaks,
  type Floor,
  type Range,
  roofHeight,
} from "./ranges";
import type { Point } from "./types";

export function foundation(b: Builder, side: Side, surface: string) {
  const { site } = b;
  for (const s of side.spans) {
    if (s.edge === undefined || !s.offsets || !site.terrain) continue;
    const i = s.edge;
    const ground = (d: number) =>
      sample(
        [at(site.terrain ?? [], i), at(site.terrain ?? [], i + 1)],
        d / length(edge(site.ring, i)),
      );
    const a = wallPoint(side, s.start),
      c = wallPoint(side, s.end);
    b.face(b.key("plinth", s), surface, [
      vertex(a, ground(s.offsets[0])),
      vertex(c, ground(s.offsets[1])),
      vertex(c, site.floor),
      vertex(a, site.floor),
    ]);
  }
}
export function cap(
  b: Builder,
  ring: Point[],
  z: number,
  surface: string,
  key: string,
  down = false,
) {
  for (const face of triangles(ring))
    b.face(
      key,
      surface,
      (down ? face.reverse() : face).map((p) => vertex(p, z)),
    );
}

export function arch(o: Opening, reduced: boolean): Point[] {
  const { centre, width, head, sill } = o;
  const radius = width / 2;
  if (o.row.shape === "flat")
    return [
      [centre - radius, head],
      [centre + radius, head],
    ];
  const steps = reduced ? 4 : 12;
  const rise = Math.min(
    head - sill,
    radius *
      (o.row.shape === "segmental" ? 0.5 : o.row.shape === "pointed" ? 1.5 : 1),
  );
  return Array.from({ length: steps + 1 }, (_, i) => {
    const x = (2 * i) / steps - 1;
    const h =
      o.row.shape === "pointed"
        ? Math.sqrt(1 - Math.abs(x))
        : Math.sqrt(1 - x * x);
    return [centre + x * radius, head - rise * (1 - h)];
  });
}
function archHeight(arc: Point[], x: number) {
  const i = arc.findIndex((p) => p[0] >= x);
  if (i <= 0) return at(arc, 0)[1];
  const [a, h] = at(arc, i - 1),
    [c, k] = at(arc, i);
  return sample([h, k], (x - a) / (c - a));
}
function frameBays(side: Side, openings: Opening[]) {
  const xs = openings.map((o) => o.centre).sort((a, b) => a - b);
  return [0, ...xs.slice(1).map((x, i) => (x + at(xs, i)) / 2), side.length];
}
export function pack(cells: number[]) {
  return cells.reduce((n, c, i) => n + c * 4 ** i, 0);
}

function wall(
  b: Builder,
  ranges: Range[],
  r: Range,
  floor: Floor,
  side: Side,
  index: number,
  openings: Opening[],
  galleries: Balcony[],
) {
  const { base, height, level, spec } = floor;
  const loc = { range: r.index, level, side: index };
  if (level === 1) foundation(b, side, spec.surface);
  if (spec.support === "posts") return;
  const top = floor === r.floors.at(-1);
  const head = (x: number) =>
    top ? roofHeight(r.roof, wallPoint(side, x)) : base + height;
  const cuts = top ? breaks(r.roof, side) : [];
  const arcs = openings.map((o) => arch(o, b.reductions.includes("facets")));
  for (const arc of arcs) for (const [x] of arc) cuts.push(x);
  const runs = galleries.flatMap((g) => g.runs).filter((run) => run.out);
  for (const run of runs) cuts.push(run.start, run.end);
  const bays = frameBays(side, openings);
  const pattern = spec.pattern;
  const banded = pattern && b.reductions.includes("bands");
  const frameKeys = new Map<number, string>();
  if (pattern) cuts.push(...bays);
  for (const s of side.spans) {
    const neighbour =
      s.neighbour === undefined ? undefined : at(ranges, s.neighbour).roof;
    const stops = [
      s.start,
      ...[...cuts, ...(neighbour ? breaks(neighbour, side) : [])]
        .filter((x) => x > s.start && x < s.end)
        .sort((a, b) => a - b),
      s.end,
    ];
    const key = b.key(spec.support === "frame" ? "frame" : "wall", {
      ...loc,
      edge: s.edge,
    });
    if (s.edge !== undefined) frameKeys.set(s.edge, key);
    for (let i = 1; i < stops.length; i++) {
      const a = at(stops, i - 1),
        c = at(stops, i),
        mid = (a + c) / 2;
      if (micro(c - a) <= 0) continue;
      const out = runs.find((t) => t.start <= mid && mid <= t.end)?.out ?? 0;
      const bay = bays.findIndex((x) => x > mid) - 1;
      const point = (x: number, z: number): Vertex => {
        const p = vertex(wallPoint(side, x, out), z);
        if (pattern) {
          const start = at(bays, bay),
            end = at(bays, bay + 1);
          const u = (x - start) / (end - start);
          const v = (z - base) / height / 3;
          if (banded) {
            const first = bay - (bay % 12);
            const sequence = pack(
              Array.from(
                { length: Math.min(12, bays.length - 1 - first) },
                (_, j) => at(pattern.cells, first + j),
              ),
            );
            p.band = [
              sequence,
              -1 - pattern.base,
              (bay % 12) + Math.min(u, 0.999999),
            ];
            p.uv = [0, v];
          } else p.uv = [(at(pattern.cells, bay) + u) / 4, pattern.base + v];
        }
        return p;
      };
      function panel(lo: Point, hi: Point) {
        const l = hi[0] - lo[0],
          h = hi[1] - lo[1];
        if (l <= 0 && h <= 0) return;
        const surface = pattern?.surface ?? spec.surface;
        if (l < 0 || h < 0) {
          const t = l / (l - h),
            join = point(sample([a, c], t), sample(lo, t));
          b.face(
            key,
            surface,
            l < 0
              ? [join, point(c, lo[1]), point(c, hi[1])]
              : [point(a, lo[0]), join, point(a, hi[0])],
          );
        } else
          b.face(key, surface, [
            point(a, lo[0]),
            point(c, lo[1]),
            point(c, hi[1]),
            point(a, hi[0]),
          ]);
      }
      const low = (x: number) =>
        neighbour
          ? Math.max(base, roofHeight(neighbour, wallPoint(side, x)))
          : base;
      let bottom: Point = [low(a), low(c)];
      const holes = openings
        .map((o, j) => ({ o, arc: at(arcs, j) }))
        .filter(({ o }) => Math.abs(mid - o.centre) < o.width / 2)
        .sort((a, b) => a.o.sill - b.o.sill);
      for (const { o, arc } of holes) {
        panel(bottom, [base + o.sill, base + o.sill]);
        bottom = [base + archHeight(arc, a), base + archHeight(arc, c)];
      }
      panel(bottom, [head(a), head(c)]);
    }
  }
  if (spec.support === "frame" && (!pattern || !banded)) {
    for (const x of bays) {
      const span = side.spans.find((s) => x >= s.start && x <= s.end);
      const key =
        span?.edge === undefined ? undefined : frameKeys.get(span.edge);
      if (!key || span?.shared) continue;
      const a = wallPoint(side, Math.max(0, x - 0.05), 0.015),
        c = wallPoint(side, Math.min(side.length, x + 0.05), 0.015);
      b.face(key, spec.surface, [
        vertex(a, base),
        vertex(c, base),
        vertex(c, base + height),
        vertex(a, base + height),
      ]);
    }
  }
}

function balcony(b: Builder, g: Balcony, floor: Floor) {
  const wall = at(floor.sides, g.side);
  const { depth, surface } = g.spec;
  const low = floor.base,
    high = low + floor.height,
    key = b.key("gallery", g);
  const start = at(g.runs, 0).start,
    end = at(g.runs, -1).end;
  const p = (x: number, d: number, z: number) =>
    vertex(wallPoint(wall, x, d), z);
  b.face(key, surface, [
    p(start, depth, low),
    p(end, depth, low),
    p(end, 0, low),
    p(start, 0, low),
  ]);
  for (let i = 0; i <= g.bays; i++) {
    const x = start + ((end - start) * i) / g.bays;
    const bottom = g.spec.support === "piers" ? b.site.floor : low - 0.16;
    b.face(key, surface, [
      p(x - 0.07, depth, bottom),
      p(x + 0.07, depth, bottom),
      p(x + 0.07, depth, low),
      p(x - 0.07, depth, low),
    ]);
    b.face(key, surface, [
      p(x, 0, bottom),
      p(x, depth, bottom),
      p(x, depth, low),
      p(x, 0, low),
    ]);
  }
  for (const { start: a, end: c, out } of g.runs)
    if (out) {
      b.face(key, surface, [
        p(a, 0, low),
        p(a, out, low),
        p(a, out, high),
        p(a, 0, high),
      ]);
      b.face(key, surface, [
        p(c, out, low),
        p(c, 0, low),
        p(c, 0, high),
        p(c, out, high),
      ]);
      b.face(key, surface, [
        p(a, out, high),
        p(c, out, high),
        p(c, 0, high),
        p(a, 0, high),
      ]);
    }
}
function metres(b: Builder, surface: string): Point {
  return b.catalogue.materials.surfaces[b.surface(surface)]?.repeat ?? [1, 1];
}
/** An upright strip under a roof's edge from `a` to `c`, with U along the edge and V square to it. */
function board(
  b: Builder,
  key: string,
  r: Range,
  side: Board,
  a: Point,
  c: Point,
) {
  const { faces, spec } = r.roof;
  const { surface = spec.surface } = spec.edge ?? {};
  const height = (p: Point) => roofHeight(r.roof, p);
  const slant = (p: Point, q: Point) =>
    Math.hypot(length(sub(q, p)), height(q) - height(p));
  const start = (p: Point) => length(sub(p, side.a));
  // A side can change slope, so add up the pieces before this one.
  let before = 0;
  for (const face of faces)
    for (const [i, p] of face.entries()) {
      const q = at(face, i + 1);
      if (borders(side, p, q) && micro(start(q)) <= micro(start(a)))
        before += slant(p, q);
    }
  const along = sub(c, a),
    span = length(along),
    climb = height(c) - height(a),
    whole = slant(a, c);
  if (micro(span) === 0) return;
  const under = spec.thickness ?? 0;
  const bottom = height(a) - under - side.drop;
  // Saw a gable's board off level with whatever it meets at its lower end.
  const [first, last] = side.ends ?? [Infinity, Infinity];
  const foot =
    climb > 0 ? height(side.a) - under - first : height(side.b) - under - last;
  const strip: Point[] = [
    [0, bottom],
    [span, bottom + climb],
    [span, height(c)],
    [0, height(a)],
  ];
  const repeat = metres(b, surface);
  b.face(
    key,
    surface,
    clip(strip, (p) => p[1] - foot).map(([x, z]) =>
      vertex(move(a, along, x / span), z, [
        (before + (x * span + (z - bottom) * climb) / whole) / repeat[0],
        ((z - bottom) * span - x * climb) / whole / repeat[1],
      ]),
    ),
  );
}
/** Whether an edge of a roof face lies along a side. */
function borders(side: Board, p: Point, q: Point) {
  return on(side.a, side.b, p) && on(side.a, side.b, q);
}
function roof(b: Builder, r: Range) {
  const { spec, box, faces } = r.roof;
  const height = (p: Point) => roofHeight(r.roof, p);
  const key = b.key("roof", { range: r.index });
  const strip = spec.band
    ? region(b.catalogue, b.surface(spec.surface), spec.band)
    : undefined;
  for (const face of faces) {
    const low = face.reduce((a, p) => (height(p) < height(a) ? p : a));
    const high = face.reduce((a, p) => (height(p) > height(a) ? p : a));
    // The direction of level courses need not be parallel to any clipped edge.
    const run = sub(high, low);
    const third = face.find((p) => Math.abs(cross(run, sub(p, low))) > 1e-9);
    const axis =
      third && height(high) - height(low) > 1e-9
        ? unit(
            move(
              sub(third, low),
              run,
              -(height(third) - height(low)) / (height(high) - height(low)),
            ),
          )
        : box.x;
    const slope = (p: Point) =>
      Math.hypot(
        dot(sub(p, low), [-axis[1], axis[0]]),
        height(p) - height(low),
      );
    const repeat = strip?.repeat ??
      b.catalogue.materials.surfaces[spec.surface]?.repeat ?? [1, 1];
    const v = (p: Point) =>
      (height(high) - height(low) > 1e-9
        ? slope(p)
        : dot(sub(p, box.origin), box.y)) / repeat[1];
    const min = Math.min(...face.map((p) => dot(sub(p, low), axis)));
    const u = (p: Point) => (dot(sub(p, low), axis) - min) / repeat[0];
    const bands = strip && b.reductions.includes("bands");
    const n =
      strip && !bands ? Math.max(1, Math.ceil(Math.max(...face.map(v)))) : 1;
    const columns = strip
      ? Math.max(1, Math.ceil(Math.max(...face.map(u))))
      : 1;
    for (let i = 0; i < n; i++) {
      const row =
        n === 1
          ? face
          : clip(
              clip(face, (p) => v(p) - i),
              (p) => i + 1 - v(p),
            );
      for (let j = 0; j < columns; j++) {
        const piece =
          columns === 1
            ? row
            : clip(
                clip(row, (p) => u(p) - j),
                (p) => j + 1 - u(p),
              );
        if (piece.length < 3) continue;
        b.face(
          key,
          spec.surface,
          piece.map((p) => {
            const x = u(p) - j;
            const vert = vertex(p, height(p), [x, v(p)]);
            if (strip) {
              vert.uv = [
                strip.x + strip.w * x,
                bands ? strip.y : strip.y + strip.h * (v(p) - i),
              ];
              if (bands) vert.band = [strip.y, strip.h, v(p)];
            }
            return vert;
          }),
        );
      }
    }
    if (spec.thickness) {
      const thickness = spec.thickness;
      // Seen from below, U runs right along level courses and V up the slope.
      const climb = dot(run, left(axis)) < 0 ? -1 : 1;
      const up = move([0, 0], left(axis), climb);
      const rise = height(high) - height(low);
      const slope = rise > 1e-9 ? rise / dot(run, up) : 0;
      const size = metres(b, spec.soffit ?? spec.surface);
      const under = (p: Point): Point => [
        dot(sub(p, box.origin), left(up)) / size[0],
        // Every piece of a slope measures V from the level of the eaves.
        (slope
          ? ((height(p) - r.roof.eaves) * Math.hypot(1, slope)) / slope
          : dot(sub(p, box.origin), up)) / size[1],
      ];
      b.face(
        key,
        spec.soffit ?? spec.surface,
        face
          .toReversed()
          .map((p) =>
            vertex(
              p,
              height(p) - thickness,
              spec.soffit ? under(p) : undefined,
            ),
          ),
      );
      for (const [i, a] of face.entries()) {
        const c = at(face, i + 1);
        const side = r.roof.boards?.find((s) => borders(s, a, c));
        if (side) {
          board(b, key, r, side, a, c);
          continue;
        }
        b.face(key, spec.surface, [
          vertex(a, height(a) - thickness),
          vertex(c, height(c) - thickness),
          vertex(c, height(c)),
          vertex(a, height(a)),
        ]);
      }
    }
  }
}

export function drawShell(
  b: Builder,
  ranges: Range[],
  openings: Opening[],
  galleries: Balcony[],
) {
  for (const r of ranges) {
    for (const [i, floor] of r.floors.entries()) {
      if (i && floor.sides !== at(r.floors, i - 1).sides)
        cap(
          b,
          floor.ring,
          floor.base,
          floor.spec.surface,
          b.key("soffit", { range: r.index, level: floor.level }),
          true,
        );
      for (const [j, s] of floor.sides.entries()) {
        const here = (o: Opening | Balcony) =>
          o.range === r.index && o.side === j && o.level === floor.level;
        wall(
          b,
          ranges,
          r,
          floor,
          s,
          j,
          openings.filter(here),
          galleries.filter(here),
        );
      }
      for (const g of galleries)
        if (g.range === r.index && g.level === floor.level)
          balcony(b, g, floor);
    }
    roof(b, r);
  }
}
