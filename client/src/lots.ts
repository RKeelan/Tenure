import { roundingOf } from "./align";
import {
  approach,
  bounds,
  distance,
  hits,
  meet,
  meeting,
  obstruction,
  outline,
  panel,
  reach,
  strip,
  walk,
  type Segment,
  type Strip,
  type Well,
} from "./access";
import type { Interval, Point, Site } from "./buildings";
import {
  at,
  cross,
  dot,
  edge,
  frame,
  inside,
  left,
  length,
  move,
  on,
  rectangle,
  snap,
  sub,
  unit,
} from "./buildings/geometry";
import { laneDepths, shallowest } from "./infer";
import { corridor } from "./outdoors";
import type { Fixture } from "./project";
import type { Town } from "./town";

export type Parcel = NonNullable<Town["parcels"]>[number];
export type Survey = Fixture["layers"]["parcels"][number];
export type Fence = { line: Segment; kind: string };

/** A house with a yard behind it, in a frame with the rear boundary at zero. */
export interface Home {
  site: Site;
  /** Rear walls, longest first. A house with a wing has more than one. */
  faces: Interval[];
  axis: Point;
  out: Point;
  box: ReturnType<typeof frame>;
  width: number;
  /** Distance from the rear boundary to the longest rear wall. */
  depth: number;
  /** How much of the size of the yard rounding can hide, in metres. */
  slack: number;
  /** Distance from the rear boundary to the furthest rear wall. */
  limit: number;
  /** Middle of the longest rear wall. */
  door: Point;
}
export interface Lane {
  /** Distance from the rear boundary to the middle of the lane. */
  v: number;
  /** The whole lane, which can continue through other yards. */
  strip: Strip;
  /** Where to leave the lane for the well. */
  end?: Point;
}
export interface Lot {
  lot: Parcel;
  survey: Survey;
  ring: Point[];
  occupants: Site[];
  /** Buildings in and around the lot. */
  nearby: Site[];
  /** Surveyed fences in and around the lot. */
  surveyed: Segment[];
  homes: Home[];
  /** Common ground, with no fence or gate at the back. */
  open: boolean;
  /** The well shared with other lots, if there is one. */
  well?: Well;
  /** A rectangular yard as wide as its house. */
  regular: boolean;
  /** Inferred fences. Empty if the parcel has surveyed ones. */
  fences: Fence[];
  lane?: Lane;
  /** Why the lane doesn't lead to the well. */
  reason?: string;
}

/** Kinds of house that have a yard. */
export const homes = new Set(["house", "small-house", "lodging-house"]);
const dwellings = new Set([...homes, "cottage", "farmhouse", "great-house"]);
// A well this close to the rear boundary serves the yards around it. One
// further inside a yard belongs to the household, and one further outside
// is out of reach of a lane inside the boundary.
const common = 3.5;
const outside = reach - shallowest;
// The back lane between a rear fence and the rear boundary.
export const backLane = 1;
const metres = ([x, y]: Point): Point => [x / 10, y / 10];

type Frame = ReturnType<typeof frame>;

/** Whether the corners are at whole decimetres. Any others are exact. */
const whole = (ring: Point[]) =>
  ring.flat().every((n) => Math.abs(n * 10 - Math.round(n * 10)) < 1e-6);

/**
 * A frame for a rectangular lot, seen from the side in direction x. On a
 * slanted street rounding leaves a lot a little out of square. Its frame then
 * follows the recorded sides, with the size that the lot has when squared.
 */
export function plotOf(ring: Point[], x: Point): Frame | undefined {
  if (rectangle(ring)) return frame(ring, x);
  if (ring.length !== 4) return;
  if (!whole(ring)) return;
  // The turns that make each side square, as far as rounding explains.
  const turns = ring.map((_, i): Point => {
    const d = edge(ring, i),
      [c, s] = unit(d).map(Math.abs) as Point;
    const slack = Math.asin(Math.min(1, (0.1 * (c + s)) / length(d)));
    const angle = Math.atan2(d[1], d[0]) - Math.atan2(x[1], x[0]);
    const off = angle - (Math.PI / 2) * Math.round(angle / (Math.PI / 2));
    return [off - slack, off + slack];
  });
  const least = Math.max(...turns.map((t) => t[0])),
    most = Math.min(...turns.map((t) => t[1]));
  if (least > most) return;
  // A lot that could be along the axes is recorded exactly.
  const axes = Math.atan2(x[1], x[0]);
  const lean = axes - (Math.PI / 2) * Math.round(axes / (Math.PI / 2));
  if (lean + least <= 0 && lean + most >= 0) return;

  const facing = ring.map((_, i) => dot(unit(edge(ring, i)), x));
  const first = facing.indexOf(Math.max(...facing));
  const [a, b, c, d] = [0, 1, 2, 3].map((k) => at(ring, first + k)) as [
    Point,
    Point,
    Point,
    Point,
  ];
  const mean = (p: Point, q: Point) =>
    Math.round((length(p) + length(q)) * 5) / 10;
  const along = mean(sub(b, a), sub(c, d)),
    across = mean(sub(d, a), sub(c, b));
  // The projective map from the rectangle to the lot keeps lines straight.
  const [p, q] = [sub(b, c), sub(d, c)],
    rest = sub(sub(a, b), sub(d, c));
  const g = cross(rest, q) / cross(p, q),
    h = cross(p, rest) / cross(p, q);
  const right = sub(move([0, 0], b, 1 + g), a),
    up = sub(move([0, 0], d, 1 + h), a);
  const point = (u: number, v: number): Point => {
    const [s, t] = [u / along, v / across];
    const [px, py] = move(move(a, right, s), up, t);
    const w = 1 + g * s + h * t;
    return [px / w, py / w];
  };
  const inverse = (o: Point): Point => {
    const e = sub(o, a),
      i = move(right, o, -g),
      j = move(up, o, -h);
    const den = cross(i, j);
    return [(along * cross(e, j)) / den, (across * cross(i, e)) / den];
  };
  const axis = unit(sub(b, a));
  return {
    x: axis,
    y: left(axis),
    origin: a,
    along,
    across,
    point,
    u: (o) => inverse(o)[0],
    v: (o) => inverse(o)[1],
  };
}

function findHome(site: Site, ring: Point[]): Home | undefined {
  const [first] = site.courtFaces ?? [];
  if (!homes.has(site.kind) || !first) return;
  const axis = unit(edge(site.ring, first.edge));
  const plot = plotOf(ring, axis),
    box = plot ?? frame(ring, axis);
  // Rounding to a decimetre recovers the depth of a squared lot.
  const deep = (p: Point) =>
    plot && !rectangle(ring) ? Math.round(box.v(p) * 10) / 10 : snap(box.v(p));
  // The order of the walls doesn't depend on where the footprint begins.
  const walls = (site.courtFaces ?? [])
    .map((face) => {
      const side = unit(edge(site.ring, face.edge));
      const middle = (face.start + face.end) / 2;
      const door = move(at(site.ring, face.edge), side, middle);
      const size = snap(face.end - face.start);
      return { face, door, size, u: snap(box.u(door)), v: deep(door) };
    })
    .sort((a, b) => b.size - a.size || b.v - a.v || a.u - b.u);
  const { door, v } = at(walls, 0);
  return {
    site,
    faces: walls.map((w) => w.face),
    axis,
    out: [axis[1], -axis[0]],
    box,
    width: snap(box.along),
    depth: v,
    slack: plot && whole(ring) ? 0.1 * roundingOf(axis) : 0,
    limit: Math.max(...walls.map((w) => w.v)),
    door,
  };
}

/** Decide whether a lot is private or shared, and where a private one has its fences. */
export function classify(
  lot: Parcel,
  survey: Survey,
  sites: Site[],
  wells: Well[],
  surveys: Segment[],
  held?: Map<string, boolean[]>,
): Lot {
  const ring = outline(lot.ring);
  const occupants = sites.filter((s) => lot.structures.includes(s.id));
  const extent = bounds(ring, reach);
  // The street house comes before any house behind it.
  const found = occupants
    .flatMap((s) => findHome(s, ring) ?? [])
    .sort((a, b) => b.depth - a.depth);
  const serves = ({ box, width }: Home, { point }: Well) => {
    const u = snap(box.u(point)),
      v = snap(box.v(point));
    return (
      u > -common && u < snap(width + common) && v > -outside && v < common
    );
  };
  const [well] = wells
    .filter((w) => found.some((h) => serves(h, w)))
    .map((w) => ({
      w,
      d: inside(ring, w.point) ? 0 : snap(distance(w.point, ring)),
    }))
    .sort((a, b) => a.d - b.d)
    .map(({ w }) => w);
  const count = occupants.filter((s) => dwellings.has(s.kind)).length;
  const shared = lot.use === "court" || count > 1 || !!well;
  const open = lot.use === "court" || !!well;
  const [home] = found;
  if (home && !lot.use)
    lot.use = !shared ? "yard" : well ? "well court" : "shared yard";
  const regular =
    !!home &&
    home.depth + home.slack >= 4 &&
    home.width + home.slack >= 4 &&
    fills(home);
  /** Whether a lot is a rectangle as wide as its house. */
  function fills({ site, box, faces, axis, slack }: Home) {
    if (
      rectangle(ring) &&
      faces.some((f) => Math.abs(box.along - f.end + f.start) <= 0.01)
    )
      return true;
    if (!slack || !plotOf(ring, axis)) return false;
    const walls = held?.get(site.id);
    const corners = site.ring.length;
    return faces.some((f) => {
      const face = edge(site.ring, f.edge);
      const size = length(face);
      const point = (d: number) => move(at(site.ring, f.edge), unit(face), d);
      const [p, q] = [point(f.start), point(f.end)];
      // The wall that meets the face there is along the side of the lot, or
      // the face ends on the side.
      const ends = (corner: boolean, wall: number, off: number) => {
        const k = (wall + corners) % corners;
        const along = Math.abs(dot(unit(edge(site.ring, k)), box.y)) > 0.99;
        return corner && along && walls ? !!walls[k] : Math.abs(off) < 0.05;
      };
      return (
        ends(f.start < 1e-6, f.edge - 1, box.u(p)) &&
        ends(size - f.end < 1e-6, f.edge + 1, box.u(q) - box.along) &&
        Math.abs(box.v(p) - box.v(q)) < 0.3
      );
    });
  }
  const plan: Lot = {
    lot,
    survey,
    ring,
    occupants,
    nearby: sites.filter((s) => meet(bounds(s.ring), extent)),
    surveyed: surveys.filter((line) => meet(bounds(line, panel), extent)),
    homes: found,
    open,
    well,
    regular,
    fences: [],
  };
  if (survey.fences?.length) return plan;
  const gates = (survey.routes ?? [])
    .filter((r) => r.gate)
    .map((r) => metres(at(r.path, -1)));
  if (home && !open)
    plan.fences =
      regular && !gates.length ? yardFences(home) : boundary(ring, home, gates);
  // The sides of a regular one depend on its lane.
  if (home && open && !regular) plan.fences = boundary(ring, home, gates, 3);
  // A surveyed gate stands in a fence even where none would be inferred.
  for (const p of gates) {
    if (plan.fences.some(({ line: [a, b] }) => on(a, b, p))) continue;
    const i = ring.findIndex((a, j) => on(a, at(ring, j + 1), p));
    if (i >= 0)
      plan.fences.push({
        line: [at(ring, i), at(ring, i + 1)],
        kind: "fence",
      });
  }
  return plan;
}

function yardFences(home: Home): Fence[] {
  const { box, site } = home;
  return [
    {
      line: [box.point(0, backLane), box.point(box.along, backLane)],
      kind: site.seed % 3 ? "fence" : "hurdle",
    },
    ...sideFences(home, backLane),
  ];
}

function sideFences({ box, depth }: Home, from: number): Fence[] {
  if (from > depth - 0.1) return [];
  return [0, box.along].map((u) => ({
    line: [box.point(u, from), box.point(u, depth)],
    kind: "fence",
  }));
}

// Fence the boundary as far back as the furthest rear wall, or all of it if
// there is a gate further forward. Open ground has fences only along its
// sides, beginning at a distance from the rear.
function boundary(
  ring: Point[],
  { box, out, limit }: Home,
  gates: Point[],
  from?: number,
) {
  const to = gates.some((p) => box.v(p) > limit + 1e-6) ? Infinity : limit;
  return ring.flatMap((p, i): Fence[] => {
    const side = edge(ring, i),
      [x, y] = unit(side);
    if (from !== undefined && dot([y, -x], out) > 0.7) return [];
    const v = box.v(p),
      rise = box.v(at(ring, i + 1)) - v;
    // Clip the side to the heights between from and to.
    let start = 0,
      end = 1;
    for (const [sign, bound] of [
      [1, from ?? -Infinity],
      [-1, to],
    ] as const) {
      if (!Number.isFinite(bound)) continue;
      const slack = sign * (v - bound),
        rate = sign * rise;
      if (Math.abs(rate) < 1e-6) {
        if (slack < 1e-6) end = 0;
      } else if (rate > 0) start = Math.max(start, -slack / rate);
      else end = Math.min(end, -slack / rate);
    }
    if ((end - start) * length(side) <= 0.1) return [];
    const line: Segment = [move(p, side, start), move(p, side, end)];
    return [{ line, kind: "fence" }];
  });
}

/**
 * Give neighbouring yards that share a well a lane on one line. Choose the
 * line that connects the most yards to the well.
 */
export function layLanes(
  lots: Lot[],
  sites: Site[],
  wells: Well[],
  surveys: Segment[],
) {
  const lanes: Strip[] = [];
  for (const row of rows(lots)) {
    const base = rowFrame(row);
    const slack = Math.max(...row.map((r) => r.home.slack));
    const spans = row.map(({ home: { box } }) => {
      const u = base.u(box.point(0, 0));
      const end = slack ? base.u(box.point(box.along, 0)) : u + box.along;
      return [u, end] as Point;
    });
    const options = laneDepths(
      base,
      Math.min(...spans.map((s) => s[0])),
      Math.max(...spans.map((s) => s[1])),
      Math.max(...row.map((r) => r.home.depth)),
      wells,
    ).map((v) => {
      const yards = row.map(({ plan, home }, i) => ({
        plan,
        span: at(spans, i),
        reason: obstacle(
          plan,
          home,
          v,
          wells,
          slack ? { box: base, span: at(spans, i) } : undefined,
        ),
      }));
      const clear = yards
        .filter((y) => !y.reason)
        .sort((a, b) => a.span[0] - b.span[0]);
      const runs: { from: number; to: number; plans: Lot[] }[] = [];
      for (const { plan, span } of clear) {
        const last = runs.at(-1),
          [from, to] = span;
        // A surveyed fence between two yards ends the lane.
        const seam = strip(
          base.point(from - 0.3, v),
          base.point(from + 0.3, v),
        );
        if (
          last &&
          Math.abs(from - last.to) < 0.05 + slack &&
          !surveys.some((line) => meeting(seam, line))
        ) {
          last.to = to;
          last.plans.push(plan);
        } else runs.push({ from, to, plans: [plan] });
      }
      const well = at(row, 0).plan.well;
      const joined = runs.map((run) => ({
        ...run,
        end: well && leave(base, run, v, well, sites, wells, surveys),
      }));
      const reached = joined
        .filter((r) => r.end)
        .reduce((n, r) => n + r.plans.length, 0);
      return { v, yards, joined, reached, clear: clear.length };
    });
    const [best] = options.sort(
      (a, b) => b.reached - a.reached || b.clear - a.clear,
    );
    if (!best) {
      for (const { plan } of row) plan.reason = "Yard too shallow for a lane";
      continue;
    }
    for (const { plan, reason } of best.yards) plan.reason = reason;
    for (const { from, to, plans, end } of best.joined) {
      // Stop beside the fences at the two ends of the lane.
      const inset = panel + 0.01 + slack;
      const lane = strip(
        base.point(from + inset, best.v),
        base.point(to - inset, best.v),
      );
      lanes.push(lane);
      for (const plan of plans) {
        plan.lane = { v: best.v, strip: lane, end };
        if (!end) plan.reason = "Lane ends before the well";
      }
    }
  }
  for (const plan of lots) {
    const [home] = plan.homes;
    if (!home || !plan.open || !plan.regular || plan.survey.fences?.length)
      continue;
    const from = snap(Math.max(3, (plan.lane?.v ?? 0) + 0.8));
    plan.fences.push(...sideFences(home, from));
  }
  return lanes;
}

type Row = { plan: Lot; home: Home }[];

/** The rear corners of a lot, as they are recorded. */
const rear = ({ box }: Home) => [box.point(0, 0), box.point(box.along, 0)];

/**
 * A frame along the rear of a row. On a slant, rounding turns each lot a
 * little, so the frame runs between the corners that are furthest apart.
 */
function rowFrame(row: Row) {
  const { home } = at(row, 0);
  if (!row.some((r) => r.home.slack)) return home.box;
  const corners = row
    .flatMap((r) => rear(r.home))
    .sort((a, b) => dot(sub(a, b), home.axis));
  const [a, b] = [at(corners, 0), at(corners, -1)];
  return frame([a, b], unit(sub(b, a)));
}

function rows(lots: Lot[]) {
  const result: Row[] = [];
  for (const plan of lots) {
    const [home] = plan.homes;
    if (!home || !plan.open || !plan.regular) continue;
    const row = result.find((r) => {
      const { plan: other, home: first } = at(r, 0);
      if (!plan.well || other.well !== plan.well) return false;
      if (!home.slack && !first.slack)
        return (
          dot(first.axis, home.axis) > 1 - 1e-6 &&
          Math.abs(first.box.v(home.box.point(0, 0))) < 0.05
        );
      const all = [...r, { plan, home }];
      const base = rowFrame(all);
      return (
        dot(first.axis, home.axis) > 0.99 &&
        all.every(({ home }) =>
          rear(home).every((p) => Math.abs(base.v(p)) < home.slack + 0.05),
        )
      );
    });
    if (row) row.push({ plan, home });
    else result.push([{ plan, home }]);
  }
  return result;
}

/** What is in the way of a lane across a yard, at a depth in a frame for its row. */
function obstacle(
  plan: Lot,
  { box, depth }: Home,
  v: number,
  wells: Well[],
  row: { box: Pick<Frame, "point">; span: Point } = {
    box,
    span: [0, box.along],
  },
) {
  if (v > depth - walk / 2 - 0.1) return "Yard too shallow for a lane";
  const lane = strip(
    row.box.point(row.span[0] + panel + 0.01, v),
    row.box.point(row.span[1] - panel - 0.01, v),
  );
  if (hits(lane, plan.surveyed)) return "Path crosses fence";
  return obstruction(lane.shape, plan.occupants, wells);
}

function leave(
  box: Home["box"],
  { from, to }: { from: number; to: number },
  v: number,
  well: Well,
  sites: Site[],
  wells: Well[],
  surveys: Segment[],
) {
  const u = Math.max(
    from + walk / 2,
    Math.min(to - walk / 2, box.u(well.point)),
  );
  const end = box.point(u, v);
  if (length(sub(end, well.point)) > reach) return;
  const step = approach(end, well);
  if (!step) return end;
  const others = wells.filter((w) => w !== well);
  if (obstruction(step.shape, sites, others) || hits(step, surveys)) return;
  return end;
}

/** Direction of the nearest lot, so that a well turns with its surroundings. */
export function wellAxis(point: Point, parcels: Parcel[]): Point {
  let best = Infinity,
    axis: Point = [1, 0];
  for (const { ring } of parcels) {
    const d = inside(ring, point) ? 0 : distance(point, ring);
    if (d > best - 1e-3) continue;
    best = d;
    axis = unit(edge(ring, 0));
  }
  return axis;
}

/** Clear area in front of each street door. */
export function streetDoors(occupants: Site[]) {
  return occupants.flatMap((site) =>
    (site.entrances ?? []).flatMap(({ match }) => {
      const street = match && site.streets?.[match.street];
      if (!match || !street) return [];
      const axis = unit(edge(site.ring, street.edge));
      const door = move(at(site.ring, street.edge), axis, match.distance);
      const out: Point = [axis[1], -axis[0]];
      return [strip(door, move(door, out, Math.max(0.6, street.margins[0])))];
    }),
  );
}

/** The middle path of a rectangular garden. */
export function gardenPath({ lot, ring }: Lot): Strip | undefined {
  const plot = plotOf(ring, unit(edge(ring, 0)));
  if (lot.use !== "garden" || !plot) return;
  const { point, along, across } = plot;
  if (across <= 1) return;
  const line: Segment = [point(along / 2, 0), point(along / 2, across - 1)];
  return { line, shape: corridor(...line, 1.5) };
}
