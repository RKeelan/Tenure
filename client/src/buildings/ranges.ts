import {
  allowance,
  type Footprint,
  type Side,
  sides,
  split,
} from "./footprint";
import {
  area,
  at,
  bounds,
  clamp,
  clip,
  cm,
  convex,
  cross,
  dot,
  draw,
  edge,
  frame,
  left,
  length,
  micro,
  move,
  on,
  overlap,
  rectangle,
  requireFit,
  sample,
  simple,
  sub,
  triangles,
  unit,
} from "./geometry";
import type { Point, Roof, Rule, Site, Storey, Vector } from "./types";

export interface Floor {
  level: number;
  spec: Storey;
  base: number;
  height: number;
  ring: Point[];
  sides: Side[];
}
export interface Board {
  a: Point;
  b: Point;
  drop: number;
  /** For a gable, how far the boards on the sides before and after it hang below the underside. */
  ends?: Point;
}
export interface RoofPlan {
  spec: Roof;
  ring: Point[];
  box: Omit<ReturnType<typeof frame>, "point" | "u" | "v">;
  rise: number;
  pitch: number;
  eaves: number;
  hips: Point;
  ridge?: [Point, Point];
  faces: Point[][];
  /** Overhanging sides that take the edge surface, and how far each hangs below the underside. */
  boards?: Board[];
  /** Normalised slope planes in the roof frame, as coefficients of u, v and 1. */
  planes: Vector[];
}
function evaluate(box: RoofPlan["box"], [a, b, c]: Vector, p: Point) {
  const d = sub(p, box.origin);
  return a * dot(d, box.x) + b * dot(d, box.y) + c;
}
export function roofHeight(roof: RoofPlan, p: Point) {
  let t = Infinity;
  for (const plane of roof.planes)
    t = Math.min(t, evaluate(roof.box, plane, p));
  return roof.eaves + roof.rise * (roof.spec.family === "inward" ? 1 - t : t);
}
export interface Range {
  index: number;
  floors: Floor[];
  roof: RoofPlan;
  hall?: { count: number; rows: [Point, Point][] };
}
function remap(side: Side, a: Point, b: Point): Side {
  const axis = unit(sub(b, a)),
    len = length(sub(b, a)),
    scale = len / side.length;
  const spans = side.spans.map((s) => ({
    ...s,
    start: s.start * scale,
    end: s.end * scale,
  }));
  return { a, b, axis, length: len, out: [axis[1], -axis[0]], spans };
}

function project(
  site: Site,
  original: Side[],
  previous: Floor,
  level: number,
  spec: Storey,
  range: number,
) {
  const jetty = spec.jetty;
  if (!jetty) return previous.sides;
  const points = [...previous.ring];
  const moved = new Set<number>();
  for (const [i, side] of original.entries()) {
    if (
      !side.spans.some((s) =>
        jetty.edge === "principal" ? s.principal : s.street !== undefined,
      )
    )
      continue;
    const current = at(previous.sides, i);
    let advance = sample(
      jetty.distance,
      draw(site.seed, "jetty.distance", range, at(side.spans, 0).edge, level),
    );
    const ends = [i, (i + 1) % original.length];
    const directions = [
      at(previous.sides, i - 1).axis,
      unit(sub(at(previous.sides, i + 1).a, at(previous.sides, i + 1).b)),
    ];
    const deltas = directions.map((d) => {
      const k = dot(side.out, d);
      requireFit(k > 1e-9, "Jetty has no outward direction");
      const scale = jetty.mode === "along-sides" ? 1 : 1 / dot(current.out, d);
      return move([0, 0], d, scale);
    });
    const projection = (p: Point) => dot(sub(p, side.a), side.out);
    const limit = allowance(
      site,
      side,
      previous.base + previous.height,
      0,
      side.length,
      0,
      [projection(current.a), projection(current.b)],
      [dot(at(deltas, 0), side.out), dot(at(deltas, 1), side.out)],
    );
    advance = Math.min(advance, limit);
    if (micro(advance) <= 0) continue;
    for (const [j, k] of ends.entries()) {
      requireFit(!moved.has(k), "Conflicting jetty corners");
      moved.add(k);
      points[k] = move(at(points, k), at(deltas, j), advance);
    }
  }
  requireFit(
    simple(points) &&
      area(points) > 0 &&
      !site.courts?.some((c) => overlap(points, c)),
    "Invalid jetty outline",
  );
  return original.map((s, i) => remap(s, at(points, i), at(points, i + 1)));
}

/** How far a side can still advance at a height above the original edge's rights. */
function room(site: Site, source: Side, side: Side, z: number) {
  const used = [side.a, side.b].map((p) => dot(sub(p, source.a), source.out));
  return allowance(site, source, z) - Math.max(...used);
}
function overhang(site: Site, base: Side[], top: Floor, distance: number) {
  if (!distance) return top.ring;
  const offsets = top.sides.map((s, i) => {
    const limit = room(site, at(base, i), s, top.base + top.height);
    return Math.max(0, Math.min(distance, limit));
  });
  const ring = top.sides.map((s, i) => {
    const prev = at(top.sides, i - 1);
    const a = move(s.a, prev.out, at(offsets, i - 1)),
      b = move(s.a, s.out, at(offsets, i));
    return move(
      a,
      prev.axis,
      cross(sub(b, a), s.axis) / cross(prev.axis, s.axis),
    );
  });
  requireFit(
    simple(ring) &&
      area(ring) > 0 &&
      !site.courts?.some((c) => overlap(ring, c)),
    "Invalid overhang",
  );
  return ring;
}

/** The sides of a roof that take its edge surface. */
function boards(site: Site, base: Side[], top: Floor, roof: RoofPlan) {
  const { ring, box, planes, spec } = roof;
  const { edge: board, thickness = 0 } = spec;
  if (!board) return undefined;
  const all = top.sides.map((s, i): Board | null => {
    const a = at(ring, i),
      b = at(ring, i + 1);
    const out = dot(sub(a, s.a), s.out);
    if (micro(out) <= 0) return null;
    // Lots are rarely square, so an eave can slope a little. A side is a gable
    // where the slope at its middle runs along it more than across it.
    const middle = move(a, sub(b, a), 0.5);
    const [x, y] = planes.reduce((p, q) =>
      evaluate(box, q, middle) < evaluate(box, p, middle) ? q : p,
    );
    const fall = move(move([0, 0], box.x, x), box.y, y);
    const along = Math.abs(dot(fall, s.axis)),
      across = Math.abs(dot(fall, s.out));
    const kind = along > across + 1e-9 ? "gable" : "eave";
    if (board.at && board.at !== kind) return null;
    const drop = board.drop ?? 0;
    const low = Math.min(roofHeight(roof, a), roofHeight(roof, b));
    const clear = room(site, at(base, i), s, low - thickness - drop) - out;
    return {
      a,
      b,
      drop: micro(clear) >= 0 ? drop : 0,
      ends: kind === "gable" ? [0, 0] : undefined,
    };
  });
  return all.flatMap((side, i) => {
    if (!side) return [];
    const { ends } = side;
    const next = [at(all, i - 1), at(all, i + 1)].map((s) => s?.drop ?? 0);
    return [{ ...side, ends: ends && ([at(next, 0), at(next, 1)] as Point) }];
  });
}

function axis(ring: Point[], front: Point, ridge: Roof["ridge"] = "long") {
  const box = frame(ring, front);
  return ridge === "front" ||
    micro(box.along) >= micro(box.across) === (ridge === "long")
    ? front
    : left(front);
}
function roofRun(spec: Roof, box: ReturnType<typeof frame>) {
  switch (spec.family) {
    case "flat":
      return 0;
    case "lean-to":
      return box.across;
    case "inward": {
      const [u, v] = spec.opening ?? [0, 0];
      return Math.min(box.along * (1 - u), box.across * (1 - v)) / 2;
    }
    default:
      return box.across / 2;
  }
}
const rad = Math.PI / 180;
function fitHeight(
  site: Site,
  index: number,
  floors: Floor[],
  spec: Roof,
  run: number,
  nominal: boolean,
) {
  const pitch = spec.pitch ?? 0;
  let angle = sample(
    pitch,
    nominal ? 0.5 : draw(site.seed, "roof.pitch", index),
  );
  const wall = floors.reduce((s, r) => s + r.height, 0);
  const [low, high] = bounds(pitch);
  const max =
    spec.maximumRise === undefined || !run
      ? high
      : Math.min(high, Math.atan(spec.maximumRise / run) / rad);
  requireFit(low <= max + 1e-9, "Roof exceeds maximum rise");
  if (!nominal) {
    angle =
      run && index === 0
        ? clamp(Math.atan((site.height - wall) / run) / rad, low, max)
        : Math.min(angle, max);
  }
  const rise = run * Math.tan(angle * rad);
  const diff = site.height - wall - rise;
  if (!nominal && index === 0) {
    const room = floors.map(
      (r) => bounds(r.spec.height)[diff < 0 ? 0 : 1] - r.height,
    );
    const total = room.reduce((s, v) => s + v, 0);
    if (total)
      for (const [i, r] of floors.entries())
        r.height += at(room, i) * Math.min(1, diff / total);
  }
  let z = site.floor;
  for (const r of floors) {
    r.base = z;
    z += r.height;
  }
  if (!nominal)
    requireFit(
      index === 0
        ? cm(z - site.floor + rise) === cm(site.height)
        : cm(z - site.floor + rise) <= cm(site.height),
      "Cannot fit design height",
    );
  return { rise, pitch: angle, eaves: z };
}

function roofPlan(
  f: Footprint,
  index: number,
  floors: Floor[],
  spec: Roof,
  nominal: boolean,
): RoofPlan {
  const top = at(floors, -1),
    base = at(floors, 0);
  const ring = overhang(f.site, base.sides, top, spec.overhang ?? 0);
  const box = frame(ring, axis(top.ring, f.front, spec.ridge));
  const { along, across, point, u, v } = box;
  const fit = fitHeight(
    f.site,
    index,
    floors,
    spec,
    roofRun(spec, box),
    nominal,
  );
  const { rise, eaves } = fit;
  const hips: Point = [0, 0];
  let ridge: RoofPlan["ridge"];
  let faces: Point[][] = [];
  const planes: Vector[] = [];
  if (spec.family === "flat") planes.push([0, 0, 0]);
  else if (spec.family === "inward") {
    requireFit(
      rectangle(top.ring) && spec.opening,
      "Inward roof needs a rectangle",
    );
    const x = (along * (1 - spec.opening[0])) / 2,
      y = (across * (1 - spec.opening[1])) / 2;
    planes.push(
      [0, 1 / y, 0],
      [-1 / x, 0, along / x],
      [0, -1 / y, across / y],
      [1 / x, 0, 0],
    );
    const outer = [
      point(0, 0),
      point(along, 0),
      point(along, across),
      point(0, across),
    ];
    const inner = [
      point(x, y),
      point(along - x, y),
      point(along - x, across - y),
      point(x, across - y),
    ];
    faces = outer.map((p, i) => [
      p,
      at(outer, i + 1),
      at(inner, i + 1),
      at(inner, i),
    ]);
  } else if (spec.family === "lean-to") {
    const drains = top.sides
      .flatMap((s, i) => {
        const y = v(at(ring, i));
        if (
          micro(y) !== micro(v(at(ring, i + 1))) ||
          (micro(y) !== 0 && micro(y) !== micro(across))
        )
          return [];
        const open = s.spans.filter((t) => !t.shared && t.edge !== undefined);
        if (!open.length) return [];
        const abuts = top.sides.some(
          (t) =>
            micro(v(t.a)) === micro(v(t.b)) &&
            Math.abs(v(t.a) - y) > across / 2 &&
            t.spans.some(
              (p) =>
                (p.neighbour === 0 && index > 0) ||
                (p.top ?? -Infinity) > eaves + rise,
            ),
        );
        return [
          { y, abuts, edge: Math.min(...open.map((t) => t.edge ?? Infinity)) },
        ];
      })
      .sort((a, b) => Number(b.abuts) - Number(a.abuts) || a.edge - b.edge);
    const low = drains[0];
    requireFit(low, "Lean-to cannot drain");
    planes.push(low.y < across / 2 ? [0, 1 / across, 0] : [0, -1 / across, 1]);
  } else {
    planes.push([0, 2 / across, 0], [0, -2 / across, 2]);
    if (
      spec.family === "hip" ||
      draw(f.site.seed, "roof.hipChance", index) < (spec.hipChance ?? 0)
    ) {
      for (const end of [0, 1]) {
        const x = end * along;
        if (
          top.sides.some(
            (s, i) =>
              micro(u(at(ring, i))) === micro(x) &&
              micro(u(at(ring, i + 1))) === micro(x) &&
              s.spans.some((t) => t.shared || t.neighbour !== undefined),
          )
        )
          continue;
        const cut = across * (spec.hipFraction ?? 0);
        hips[end] = cut;
        planes.push(end ? [-1 / cut, 0, along / cut] : [1 / cut, 0, 0]);
      }
      requireFit(micro(along - hips[0] - hips[1]) >= 0, "Hip cuts overlap");
    }
    ridge = [point(hips[0], across / 2), point(along - hips[1], across / 2)];
  }
  // A roof is the lower envelope of its slope planes. Clip triangles separately
  // when a half-plane could leave disconnected pieces of a concave face.
  if (!faces.length) {
    const pieces = convex(ring) ? [ring] : triangles(ring);
    for (const plane of planes)
      for (const piece of pieces) {
        let face = piece;
        for (const other of planes)
          if (other !== plane)
            face = clip(
              face,
              (p) => evaluate(box, other, p) - evaluate(box, plane, p),
            );
        if (face.length >= 3 && area(face) > 1e-10) faces.push(face);
      }
  }
  const roof: RoofPlan = {
    spec,
    ring,
    box: { origin: box.origin, x: box.x, y: box.y, along, across },
    ...fit,
    hips,
    ridge,
    faces,
    planes,
  };
  requireFit(
    faces.some((face) =>
      face.some((p) => cm(roofHeight(roof, p)) === cm(eaves + rise)),
    ),
    "Roof peak outside footprint",
  );
  roof.boards = boards(f.site, base.sides, top, roof);
  return roof;
}

export function planRanges(
  f: Footprint,
  rule: Rule,
  count: number,
  nominal = false,
): Range[] {
  const sequence = [...rule.storeys],
    last = at(sequence, -1);
  requireFit(
    count >= sequence.length && (count === sequence.length || last.repeat),
    "Storey sequence does not fit",
  );
  while (sequence.length < count) sequence.push(last);
  const rings = split(f, rule);
  return rings.map((ring, index) => {
    const base = sides(f, rings, index),
      floors: Floor[] = [];
    const n = index
      ? Math.min(rule.ranges?.rearStoreys ?? count, count)
      : count;
    for (let level = 1; level <= n; level++) {
      let spec = at(sequence, level - 1);
      if (index && rule.ranges?.rearHeight)
        spec = { ...spec, height: rule.ranges.rearHeight };
      const height = sample(
        spec.height,
        nominal ? 0.5 : draw(f.site.seed, "height", index, undefined, level),
      );
      const prev = floors.at(-1);
      const current = prev
        ? project(f.site, base, prev, level, spec, index)
        : base;
      floors.push({
        level,
        spec,
        base: prev ? prev.base + prev.height : f.site.floor,
        height,
        sides: current,
        ring: current.map((s) => s.a),
      });
    }
    const spec = index ? (rule.ranges?.rearRoof ?? rule.roof) : rule.roof;
    const roof = roofPlan(f, index, floors, spec, nominal);
    for (const floor of floors.slice(1))
      for (const [i, s] of floor.sides.entries()) {
        const original = at(base, i);
        const projection = (p: Point) => dot(sub(p, original.a), original.out);
        const used: Point = [projection(s.a), projection(s.b)];
        if (micro(Math.max(...used)) <= 0) continue;
        const remaining = allowance(
          f.site,
          original,
          floor.base,
          0,
          original.length,
          0,
          used,
        );
        requireFit(micro(remaining) >= 0, "Projection exceeds clearance");
      }
    const result: Range = { index, floors, roof };
    if (rule.bays) {
      const box = frame(ring, axis(ring, f.front));
      const spacing = sample(
        rule.bays.spacing,
        draw(f.site.seed, "bays.spacing", index),
      );
      const count = Math.max(
        1,
        Math.round(box.along / spacing),
        Math.ceil(micro(box.along) / micro(rule.bays.maximum)),
      );
      const a = rule.bays.aisle;
      result.hall = {
        count,
        rows: (a ? [0, a, 1 - a, 1] : [0, 1]).map((y) => [
          box.point(0, y * box.across),
          box.point(box.along, y * box.across),
        ]),
      };
    }
    return result;
  });
}

/** Positions along a wall where a roof changes slope. */
export function breaks(roof: RoofPlan, side: Side) {
  const result: number[] = [];
  for (const face of roof.faces)
    for (const [i, a] of face.entries()) {
      if (on(side.a, side.b, a)) result.push(dot(sub(a, side.a), side.axis));
      const d = edge(face, i),
        den = cross(side.axis, d);
      if (Math.abs(den) < 1e-10) continue;
      const t = cross(sub(a, side.a), side.axis) / den;
      if (t >= 0 && t <= 1) result.push(cross(sub(a, side.a), d) / den);
    }
  return result;
}
