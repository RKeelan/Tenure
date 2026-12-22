import type { Interval, Point, Site, Vector } from "./buildings";
import {
  area,
  at,
  clip,
  cross,
  dot,
  edge,
  inside,
  length,
  move,
  on,
  overlap,
  snap,
  sub,
  crosses,
  left,
  unit,
} from "./buildings/geometry";
import { corridor } from "./outdoors";
import type { Town, Package } from "./town";

type Parcel = NonNullable<Town["parcels"]>[number];
export type Route = NonNullable<Parcel["routes"]>[number];
export type Segment = [Point, Point];
export type Well = { id: string; point: Point; axis: Point };
/** A reserved area with the middle line of the path through it. */
export type Strip = { shape: Point[]; line: Segment };
export type Gate = { at: Point; axis: Point };

/** Clear width of a path, in metres. */
export const walk = 1.14;
/** Greatest distance from the end of a route to the centre of its well. */
export const reach = 2.45;
/** Clearance between the centre of a well and a path passing it. */
export const wellStep = 1.25;
/** Distance from the centre of a gate to the end of the fence beside it. */
export const post = 0.76;
/** Half the depth of a fence panel. */
export const panel = 0.12;
/** Radius of the raised step around a well. */
export const rim = 1.2;

export function strip(a: Point, b: Point): Strip {
  return { shape: corridor(a, b, walk), line: [a, b] };
}

/**
 * Find where a path meets a fence, as distances along the fence. The path
 * crosses the fence if its middle line does. It can also meet the fence by
 * passing too close beside it, or touch it at one end.
 */
export function meeting({ shape, line }: Strip, [a, b]: Segment) {
  const axis = unit(sub(b, a));
  const along = (p: Point) => dot(sub(p, a), axis),
    across = (p: Point) => dot(sub(p, a), left(axis));
  const band = clip(
    clip(shape, (p) => panel + across(p)),
    (p) => panel - across(p),
  );
  if (band.length < 3 || Math.abs(area(band)) < 1e-6) return;
  const span = band.map(along),
    from = Math.min(...span),
    to = Math.max(...span);
  if (to <= 1e-6 || from >= length(sub(b, a)) - 1e-6) return;
  const [s, t] = line.map(across);
  if (s === undefined || t === undefined) return;
  const ends = [s, t].filter((d) => Math.abs(d) < 1e-6).length;
  const beside = ends === 2 && length(sub(line[1], line[0])) > 1e-6;
  const how = beside
    ? "beside"
    : ends
      ? "touches"
      : s * t < 0
        ? "crosses"
        : "beside";
  return { from, to, how } as const;
}
export function hits(path: Strip, fences: Segment[]) {
  return fences.some((line) => meeting(path, line));
}

/** The last step from a path to the rim of its well, if it has one. */
export function approach(end: Point, { point }: Well): Strip | undefined {
  const delta = sub(end, point);
  if (length(delta) > rim + 1e-3)
    return strip(end, move(point, unit(delta), rim));
}

// A survey can put points along a straight side, for example where two
// neighbouring lots meet. They are not corners of the parcel.
export function outline(ring: Point[]) {
  return ring.filter((p, i) => !on(at(ring, i - 1), at(ring, i + 1), p));
}

// Follow the outward normal only as far as the first boundary, including
// re-entrant edges. A bent passage is supplied explicitly by the survey.
export function exit(ring: Point[], door: Point, out: Point) {
  let depth = Infinity;
  for (const [i, p] of ring.entries())
    depth = Math.min(depth, hit(door, out, [p, at(ring, i + 1)]) ?? Infinity);
  return Number.isFinite(depth) ? move(door, out, depth) : undefined;
}

/** Distance along a ray to a segment, or undefined if it misses. */
export function hit(origin: Point, out: Point, [a, b]: Segment) {
  const d = sub(b, a),
    den = cross(out, d);
  if (Math.abs(den) < 1e-8) return;
  const v = sub(a, origin),
    t = cross(v, out) / den,
    h = cross(v, d) / den;
  return t >= -1e-6 && t <= 1 + 1e-6 && h > 1e-6 ? h : undefined;
}

function contains(ring: Point[], shape: Point[]) {
  return (
    shape.every((p) => inside(ring, p)) &&
    !ring.some((p, i) => {
      const q = at(ring, i + 1);
      return (
        inside(shape, p, false) ||
        shape.some((a, j) => {
          const b = at(shape, j + 1);
          return crosses(a, b, p, q);
        })
      );
    })
  );
}

/** Fit a gate across a path in direction out, or return the reason it doesn't fit. */
export function fitGate([a, b]: Segment, p: Point, out: Point): Gate | string {
  if (snap(Math.min(length(sub(p, a)), length(sub(p, b)))) < post)
    return "Narrow gate";
  const axis = unit(sub(b, a)),
    turn = cross(axis, out);
  if (snap(walk / 2 / Math.abs(turn)) > 0.62) return "Oblique gate too narrow";
  return { at: p, axis: turn > 0 ? [-axis[0], -axis[1]] : axis };
}

// Find the exposed stretch of wall around a door. A neighbour or a street
// can take up another part of the same wall.
function doorFace(site: Site, wall: number, door: Point) {
  const offset = length(sub(door, at(site.ring, wall)));
  const known = site.courtFaces?.find(
    (f) =>
      f.edge === wall && offset >= f.start - 1e-6 && offset <= f.end + 1e-6,
  );
  if (known) return known;
  let start = 0,
    end = length(edge(site.ring, wall));
  for (const s of [...(site.shared ?? []), ...(site.streets ?? [])]) {
    if (s.edge !== wall) continue;
    if (s.end <= offset - 0.5 + 1e-6) start = Math.max(start, s.end);
    else if (s.start >= offset + 0.5 - 1e-6) end = Math.min(end, s.start);
    else return;
  }
  return { edge: wall, start, end };
}

/** Clear areas along a route and the exposed wall at its door. */
export type Fit = { strips: Strip[]; face: Interval };

// Lay out a route without changing the town. The result is the reason if
// it doesn't fit: a surveyed route is then an error, and an inferred one
// gives way to another candidate. A lane can continue outside the lot.
export function fitRoute(
  lot: Point[],
  sites: Site[],
  route: Route,
  wells: Well[],
  lane?: Point[],
): Fit | string {
  const { path, structure } = route;
  const site = sites.find((s) => s.id === structure);
  const door = path[0];
  if (!site || !door) return "Invalid court door";
  const wall = site.ring.findIndex((p, i) => on(p, at(site.ring, i + 1), door));
  if (wall < 0) return "Invalid court door";
  if (site.courtDoor && length(sub(site.courtDoor, door)) > 1e-6)
    return "Conflicting court doors";
  const face = doorFace(site, wall, door);
  if (!face) return "Court door on shared or street wall";
  const ring = outline(lot);
  const strips: Strip[] = [];
  for (const [i, b] of path.entries()) {
    if (!i) continue;
    const a = at(path, i - 1),
      v = sub(b, a);
    if (length(v) < 1e-6) return "Empty path segment";
    const part = strip(a, b),
      { shape } = part;
    // End flush with an oblique boundary instead of projecting past it.
    const j =
      i === path.length - 1
        ? ring.findIndex((p, j) => on(p, at(ring, j + 1), b))
        : -1;
    if (j >= 0) {
      const d = edge(ring, j);
      for (const k of [1, 2]) {
        const p = at(shape, k),
          t = cross(sub(b, p), d) / cross(v, d);
        if (!Number.isFinite(t) || t <= -1) return "Path leaves parcel";
        shape[k] = move(p, v, t);
      }
    }
    strips.push(part);
    // Fill the outer corner of the bend.
    if (i > 1) {
      const along = unit(sub(a, at(path, i - 2)));
      const { shape } = strip(
        move(a, along, -walk / 2),
        move(a, along, walk / 2),
      );
      strips.push({ shape, line: [a, a] });
    }
  }
  for (const { shape } of strips) {
    if (!contains(ring, shape) && !(lane && contains(lane, shape)))
      return "Path leaves parcel";
    const reason = obstruction(shape, sites, wells);
    if (reason) return reason;
  }
  if (!route.well) return { strips, face };

  // The route ends on the apron. Keep the last step to the rim clear too.
  // The step can start beside the house if the door is within reach.
  const well = wells.find((w) => w.id === route.well),
    end = at(path, -1);
  if (!well || length(sub(end, well.point)) > reach) return "Unreachable well";
  const step = approach(end, well);
  if (step) {
    const reason = obstruction(
      step.shape,
      path.length > 1 ? sites : sites.filter((s) => s !== site),
      wells.filter((w) => w !== well),
    );
    if (reason) return reason;
    strips.push(step);
  }
  return { strips, face };
}

export function obstruction(shape: Point[], sites: Site[], wells: Well[]) {
  if (sites.some((s) => overlap(shape, s.ring))) return "Path crosses building";
  if (wells.some((w) => overlapsWell(shape, w.point)))
    return "Path crosses well";
}

// The apron is walkable up to the raised well step.
export function overlapsWell(shape: Point[], well: Point) {
  return inside(shape, well) || distance(well, shape) < wellStep;
}

/** Distance from a point to an outline. */
export function distance(p: Point, ring: Point[]) {
  return Math.min(
    ...ring.map((a, i) => {
      const d = sub(at(ring, i + 1), a);
      const t = Math.max(0, Math.min(1, dot(sub(p, a), d) / dot(d, d)));
      return length(sub(p, move(a, d, t)));
    }),
  );
}

// Test the entire oriented clearance, including model overhang at either
// level of detail. The fallback is for projecting without a catalogue.
export function footprint(
  parts: Package["parts"] | undefined,
  part: string,
  p: Point,
  axis: Point,
  scale: Vector = [1, 1, 1],
) {
  const half = part === "end-post" ? 0.06 : 1;
  const depth = ["fence", "hurdle", "end-post"].includes(part) ? panel : 1;
  const [lo, hi] =
    parts?.[part]?.clearance ??
    ([
      [-half, 0, -depth],
      [half, 1, depth],
    ] as [Vector, Vector]);
  const corner = (u: number, v: number) =>
    move(move(p, axis, u * scale[0]), left(axis), -v * scale[2]);
  return [
    corner(lo[0], lo[2]),
    corner(hi[0], lo[2]),
    corner(hi[0], hi[2]),
    corner(lo[0], hi[2]),
  ];
}
export function fits(shape: Point[], ring: Point[], blocked: Point[][]) {
  return (
    contains(ring, shape) && !blocked.some((other) => overlap(shape, other))
  );
}

type Box = { x0: number; x1: number; y0: number; y1: number };
export function bounds(shape: Point[], margin = 0): Box {
  const x = shape.map((p) => p[0]),
    y = shape.map((p) => p[1]);
  return {
    x0: Math.min(...x) - margin,
    x1: Math.max(...x) + margin,
    y0: Math.min(...y) - margin,
    y1: Math.max(...y) + margin,
  };
}
export function meet(a: Box, b: Box) {
  return a.x0 < b.x1 && a.x1 > b.x0 && a.y0 < b.y1 && a.y1 > b.y0;
}
