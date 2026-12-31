import {
  anticlockwise,
  at,
  cross,
  cut,
  dot,
  edge,
  inside,
  left,
  length,
  move,
  on,
  sub,
  triangles,
  unit,
} from "./buildings/geometry";
import { bounds, overlapsWell } from "./access";
import { align, roundingOf } from "./align";
import { endWalls, grade, type Channel } from "./ground";
import { dressTown } from "./land";
import { homes } from "./lots";
import type { Report } from "./routes";
import type { Interval, Point, Site, Street, Vector } from "./buildings";
import type { Reservation, Town, Work, Package } from "./town";
import settlements from "../../rulesets/high-medieval-france/settlements.json";
import society from "../../rulesets/high-medieval-france/society.json";

/** A number of a ruleset, alone or with a note of its source. */
type Quantity = number | { value: number };
const amount = (n: Quantity) => (typeof n === "number" ? n : n.value);
/** What preparation reads of a ruleset. */
export interface Ruleset {
  id: string;
  settlements: {
    works: {
      id: string;
      form?: {
        storeys?: { least: Quantity; most: Quantity };
        roof?: { default: string };
        wall?: { default: string };
      };
    }[];
  };
  society: { wealth_bands: { id: string }[] };
}
export const france: Ruleset = {
  id: "high-medieval-france",
  settlements,
  society,
};

type Stop = { along: string; offset: number; side: Street["side"] | "centre" };
interface Structure {
  id: string;
  parcel: string;
  kind: string;
  footprint: Point[];
  height: number;
  floor?: number;
  /** Lowest projection on the court side, in metres from the floor. */
  courtLevel?: number;
  entrances?: Stop[];
  roof?: string;
  wall?: string;
}
type Wall = {
  id: string;
  kind: "town-wall";
  line: [Point, Point];
  width: number;
};
type Gate = {
  id: string;
  kind: "gate";
  on: { along: string; side: "centre"; offset: number };
};
type Tower = { id: string; kind: "tower"; at: Point };
export interface Fixture extends Pick<
  Town,
  "views" | "terrain" | "markets" | "plain" | "surfaces"
> {
  works?: Work[];
  walkStairs?: boolean;
  /** High Medieval France unless given. */
  ruleset?: Ruleset;
  /** Works to draw as plain blocks without a roof, in metres. */
  blocks?: Pick<Site, "id" | "kind" | "ring" | "height">[];
  /**
   * Cover the lots with earth, without the paving of a market hall or any
   * paths, fences, planting and outdoor objects.
   */
  undressed?: boolean;

  city: string;
  seeds: Record<string, number>;
  /** The band of wealth of each building that has one when a run starts. */
  bands?: Record<string, string>;
  reservations: Reservation[];
  layers: {
    structures: Structure[];
    finishes?: { id: string; finish: string; factor: number }[];
    establishments?: {
      id: string;
      kind: string;
      structure?: string;
      parcel?: string;
      frontage?: { edge: number; bay: number };
    }[];
    parcels: {
      id: string;
      ring: Point[];
      use?: string;
      /** Ordered decimetre points from the court door to a boundary or well apron. */
      routes?: {
        structure: string;
        path: Point[];
        gate?: boolean;
        well?: string;
      }[];
      fences?: [Point, Point][];
      points?: { kind: string; at: Point }[];
      frontage?: {
        along: string;
        from: number;
        to: number;
        side: Street["side"] | "centre";
      }[];
    }[];
    "street-nodes": { id: string; at: Point }[];
    "street-segments": {
      id: string;
      from: string;
      to: string;
      width: number;
      surveyed?: boolean;
      via?: Point[];
      works?: string[];
    }[];
    fortifications: (Wall | Gate | Tower)[];
    water: (
      | {
          id: string;
          kind: "river";
          level?: number;
          line: [Point, Point];
          width: number;
        }
      | { id: string; kind: "well"; at: Point }
    )[];
  };
}
/** A point in metres from one in decimetres. */
export const metres = ([x, y]: Point): Point => [x / 10, y / 10];
function byId<T extends { id: string }>(items: T[]) {
  const map = new Map(items.map((i) => [i.id, i]));
  return (id: string) => {
    const item = map.get(id);
    if (!item) throw Error(`Unknown feature ${id}`);
    return item;
  };
}

type Road = Fixture["layers"]["street-segments"][number];

function pieces(road: Road, node: (id: string) => { at: Point }) {
  const line = [node(road.from).at, ...(road.via ?? []), node(road.to).at];
  let offset = 0;
  return line.slice(1).flatMap((end, i) => {
    const start = at(line, i),
      delta = sub(end, start),
      size = length(delta);
    if (!size) return [];
    const from = offset;
    offset += Math.round(size);
    return [
      {
        a: metres(start),
        b: metres(end),
        axis: unit(delta),
        size: size / 10,
        from,
        to: offset,
      },
    ];
  });
}
type Piece = ReturnType<typeof pieces>[number];
/** A bend, with the sine of its angle, at an offset along a street. */
type Bend = { offset: number; turn: number };
type Line = { pieces: Piece[]; bends: Bend[] };

/** Find the bends in each street, and those where it continues as another. */
function linesOf(roads: Road[], node: (id: string) => { at: Point }) {
  const lines = roads.map((road) => ({ road, pieces: pieces(road, node) }));
  // The directions in which streets leave each node.
  const leaving = new Map<string, { id: string; axis: Point }[]>();
  for (const { road, pieces } of lines) {
    const first = pieces[0],
      last = pieces.at(-1);
    if (!first || !last) continue;
    for (const [end, axis] of [
      [road.from, first.axis],
      [road.to, move([0, 0], last.axis, -1)],
    ] as const) {
      const all = leaving.get(end) ?? [];
      all.push({ id: road.id, axis });
      leaving.set(end, all);
    }
  }
  const bend = (offset: number, a: Point, b: Point): Bend[] =>
    dot(a, b) > Math.SQRT1_2 ? [{ offset, turn: Math.abs(cross(a, b)) }] : [];
  return lines.map(({ road, pieces }) => {
    const bends = pieces
      .slice(1)
      .flatMap((r, i) => bend(r.from, at(pieces, i).axis, r.axis));
    const first = pieces[0],
      last = pieces.at(-1);
    if (first && last)
      for (const [end, offset, axis] of [
        [road.from, 0, move([0, 0], first.axis, -1)],
        [road.to, last.to, last.axis],
      ] as const) {
        // The street continues as the one that turns the least.
        const [next] = (leaving.get(end) ?? [])
          .filter((r) => r.id !== road.id)
          .sort((a, b) => dot(b.axis, axis) - dot(a.axis, axis));
        if (next) bends.push(...bend(offset, axis, next.axis));
      }
    return { id: road.id, pieces, bends };
  });
}
/** A piece of a street in front of a lot. */
type Front = Piece & {
  /** Index of the piece in the line. */
  piece: number;
  /** The part of the piece that the lot claims. */
  lo: number;
  hi: number;
  /** Offsets of the stops that a door here can serve. */
  stops: Point;
  /** Distance from the lot to the edge of the street, if they don't meet. */
  gap: number;
};

/** Furthest that a lot can stand from the edge of its street, as in validation. */
const frontageReach = 1;
/** Least depth of a yard between a house and a street that passes behind it at an angle. */
const yardDepth = 4;
/** How near a bend, in decimetres, a lot's sides can be square to the bend instead of to its street. */
const bendReach = 20;
/** How far apart rounding can move a lot and its street. */
const rounding = 0.142;

const slanted = (axis: Point) => Math.min(...axis.map(Math.abs)) > 1e-9;

/**
 * The street that a lot claims, as straight pieces along the fronts of the lot.
 * On a slant or a curve, a front is rarely exactly on the edge of a piece, but
 * it has a small gap or overlap. Move the piece up to the front there, and
 * record the gap.
 */
function frontsOf(
  plot: Point[],
  span: { side: string; from: number; to: number },
  { pieces: line, bends }: Line,
  width: number,
): Front[] {
  const whole = line.flatMap((r, piece): Front[] => {
    const scale = r.size / (r.to - r.from);
    const lo = Math.max(0, (span.from - r.from) * scale),
      hi = Math.min(r.size, (span.to - r.from) * scale);
    return hi > lo
      ? [{ ...r, piece, lo, hi, stops: [r.from, r.to], gap: 0 }]
      : [];
  });
  /** The nearest point of the line, and how far to its left a point is. */
  const locate = (p: Point) => {
    const all = line.map((r, piece) => {
      const d = sub(p, r.a);
      const t = Math.min(r.size, Math.max(0, dot(d, r.axis)));
      return {
        piece,
        apart: length(sub(d, move([0, 0], r.axis, t))),
        left: cross(r.axis, d) > 0,
        offset: r.from + (t * (r.to - r.from)) / r.size,
        /** How far the point is beyond the end of the line. */
        beyond: Math.max(
          piece ? 0 : -dot(d, r.axis),
          piece < line.length - 1 ? 0 : dot(d, r.axis) - r.size,
        ),
      };
    });
    return all.reduce((a, b) => (b.apart < a.apart ? b : a));
  };
  /**
   * How far a corner of the lot can be outside its claim, in metres. Near a
   * bend, the sides of a lot turn with it, so they meet the edge of the street
   * further along than they meet the centreline.
   */
  const outside = (offset: number) =>
    (width / 2) *
    Math.max(
      0,
      ...bends
        .filter((b) => Math.abs(b.offset - offset) <= bendReach)
        .map((b) => b.turn),
    );
  let exact = false;
  const fronts = plot.flatMap((p, i): Front[] => {
    const d = edge(plot, i),
      size = length(d);
    if (!size) return [];
    const axis = unit(d),
      out: Point = [axis[1], -axis[0]];
    // Clip the front to the claim. Rounding can move the ends of either.
    const ends = [0, size].map((d) => locate(move(p, axis, d)));
    const slack = [axis, ...ends.map((e) => at(line, e.piece).axis)].some(
      slanted,
    )
      ? rounding
      : 0;
    const offsets = ends.map((e) => e.offset);
    const from = Math.max(span.from, Math.min(...offsets) - 20 * slack),
      to = Math.min(span.to, Math.max(...offsets) + 20 * slack);
    if (to <= from) return [];
    const stops = [from, to].map((offset, k) => {
      // A corner that the claim covers is the end of the front.
      const corner = offsets.indexOf((k ? Math.max : Math.min)(...offsets));
      const end = at(ends, corner);
      const past = k ? end.offset - span.to : span.from - end.offset;
      const most = 2 * slack + outside(k ? span.to : span.from);
      if (past <= 10 * most && end.beyond <= most) return corner * size;
      const r = line.find((r) => offset <= r.to) ?? at(line, -1);
      const t = ((offset - r.from) * r.size) / (r.to - r.from);
      const along = dot(sub(move(r.a, r.axis, t), p), axis);
      return Math.min(size, Math.max(0, along));
    });
    const [start, end] = [at(stops, 0), at(stops, 1)];
    const run = Math.abs(end - start),
      sign = Math.sign(end - start);
    if (run < 1e-6) return [];
    if (span.side !== "centre" && span.side !== (sign > 0 ? "left" : "right"))
      return [];
    const gaps = [start, end].map((d) => {
      const near = locate(move(p, axis, d));
      const beside = near.left === sign > 0;
      return (beside ? near.apart : -near.apart) - width / 2;
    });
    const near = locate(move(p, axis, (start + end) / 2));
    if (
      sign * dot(axis, at(line, near.piece).axis) < 0.9 ||
      Math.max(...gaps) > frontageReach + slack + 1e-6 ||
      Math.min(...gaps) < -width / 2 - slack
    )
      return [];
    if (gaps.every((g) => Math.abs(g) < 1e-6)) {
      exact = true;
      return [];
    }
    const along = [near, ...ends]
      .map((e) => at(line, e.piece))
      .filter((r) => sign * dot(axis, r.axis) >= 0.9);
    const mean = (at(gaps, 0) + at(gaps, 1)) / 2;
    const edgeOf = (d: number) => move(move(p, axis, d), out, width / 2);
    return [
      {
        a: edgeOf(start),
        b: edgeOf(end),
        axis: move([0, 0], axis, sign),
        size: run,
        from,
        to,
        piece: near.piece,
        lo: 0,
        stops: [
          Math.min(...along.map((r) => r.from)),
          Math.max(...along.map((r) => r.to)),
        ],
        hi: run,
        gap: Math.abs(mean) <= slack ? 0 : mean,
      },
    ];
  });
  return exact || !fronts.length ? [...whole, ...fronts] : fronts;
}

function projectLot(
  site: Site,
  structure: Structure,
  lot: Fixture["layers"]["parcels"][number],
  roads: (id: string) => Road,
  line: (id: string) => Line,
  neighbours: Structure[],
) {
  const { ring } = site,
    plot = lot.ring.map(metres);
  const streets: Street[] = [],
    faced: Front[] = [],
    shared: NonNullable<Site["shared"]> = [],
    projections: NonNullable<Site["projections"]> = [];
  site.streets = streets;
  site.shared = shared;
  site.projections = projections;
  const sides = ring.map((p, i) => {
    const d = edge(ring, i),
      axis = unit(d);
    return {
      p,
      axis,
      size: length(d),
      out: [axis[1], -axis[0]] as Point,
      edge: i,
    };
  });
  for (const other of neighbours) {
    if (other === structure) continue;
    for (const { p, axis, size, edge } of sides) {
      // Two buildings on one lot can touch away from its sides, where their
      // walls are only as close as rounding leaves them.
      const slack =
        1e-6 + (other.parcel === structure.parcel ? 0.1 * roundingOf(axis) : 0);
      for (const [j, q] of other.footprint.entries()) {
        const a = sub(metres(q), p),
          b = sub(metres(at(other.footprint, j + 1)), p);
        const start = Math.max(0, dot(b, axis)),
          end = Math.min(size, dot(a, axis));
        const run = dot(sub(a, b), axis);
        // How far the other wall is from this one, a distance along it.
        const off = (d: number) =>
          cross(axis, move(b, sub(a, b), (d - dot(b, axis)) / run));
        const gaps =
          slack > 1e-6 && end > start
            ? [off(start), off(end)]
            : [cross(axis, a), cross(axis, b)];
        if (gaps.some((gap) => Math.abs(gap) > slack)) continue;
        if (end > start + slack)
          shared.push({ edge, start, end, top: other.height / 100 });
      }
    }
  }
  // A rear dwelling may share the parcel's claim to a street. Split
  // candidate fronts at projected corners and keep the first wall hit.
  const obstacles = [
    ring,
    ...neighbours
      .filter((b) => b !== structure && b.parcel === lot.id)
      .map((b) => b.footprint.map(metres)),
  ];
  for (const span of lot.frontage ?? []) {
    const road = roads(span.along),
      width = road.width / 10;
    for (const r of frontsOf(plot, span, line(road.id), width)) {
      const { piece, lo, hi } = r;
      for (const { p, edge, axis, size } of sides) {
        const sign = dot(axis, r.axis);
        // Rounding can turn a side wall a little towards the street.
        const askew = 0.1 * roundingOf(axis) * (1 / size + 1 / r.size);
        if (Math.abs(sign) < 1e-7 + askew) continue;
        const side = sign > 0 ? "left" : "right";
        if (span.side !== "centre" && side !== span.side) continue;
        const offset = dot(sub(p, r.a), r.axis);
        const a = (lo - offset) / sign,
          b = (hi - offset) / sign;
        const start = Math.max(0, Math.min(a, b)),
          end = Math.min(size, Math.max(a, b));
        if (end - start < 1e-6) continue;
        const cuts = new Set([start, end]);
        const apart = (0.1 * roundingOf(axis)) / Math.abs(sign);
        for (const corner of obstacles.flat()) {
          const t = dot(sub(corner, p), r.axis) / sign;
          if (t <= start + 1e-6 || t >= end - 1e-6) continue;
          // Rounding can part two corners that are at one point.
          if (!apart || [...cuts].every((c) => Math.abs(t - c) > apart))
            cuts.add(t);
        }
        const sorted = [...cuts].sort((a, b) => a - b);
        for (const [index, end] of sorted.entries()) {
          if (!index) continue;
          const start = at(sorted, index - 1);
          const mid = move(p, axis, (start + end) / 2);
          if (
            shared.some(
              (w) =>
                w.edge === edge &&
                w.start < (start + end) / 2 &&
                w.end > (start + end) / 2,
            )
          )
            continue;
          const normal = left(r.axis);
          const distance =
            dot(sub(mid, r.a), normal) * Math.sign(sign) - width / 2;
          if (distance < -1e-6) continue;
          if (distance > 1e-6) {
            const ray = move([0, 0], normal, -Math.sign(sign));
            const blocked = obstacles.some((points) =>
              points.some((q, i) => {
                const delta = sub(at(points, i + 1), q),
                  den = cross(ray, delta);
                if (Math.abs(den) < 1e-7) return false;
                const v = sub(q, mid),
                  t = cross(v, delta) / den,
                  u = cross(v, ray) / den;
                return t > 1e-6 && t <= distance + 1e-6 && u >= 0 && u <= 1;
              }),
            );
            if (blocked || !inside(plot, move(mid, ray, distance - 1e-6)))
              continue;
          }
          const gap = Math.max(0, distance) + r.gap;
          const near = Math.max(0, gap) / Math.abs(sign);
          const margins: Point = [
            near,
            near + (width + Math.min(0, gap)) / Math.abs(sign),
          ];
          const prior = streets.at(-1);
          if (
            prior &&
            prior.segment === road.id &&
            prior.piece === piece &&
            prior.edge === edge &&
            prior.end === start &&
            Math.abs(prior.margins[0] - near) < 1e-6 + 0.2 * roundingOf(axis)
          )
            prior.end = end;
          else {
            faced.push(r);
            streets.push({
              edge,
              start,
              end,
              segment: road.id,
              side,
              piece,
              margins,
              paving: road.works?.includes("paving") ? margins : undefined,
            });
          }
        }
      }
    }
  }
  // A front wall that stands on a neighbour's side can end a little past the
  // front of its own lot. Its street reaches the end of the wall.
  for (const s of streets) {
    const { axis, size } = at(sides, s.edge);
    const least = 0.1 * roundingOf(axis);
    const free = (d: number) =>
      ![...streets, ...shared].some(
        (o) => o !== s && o.edge === s.edge && o.start <= d && d <= o.end,
      );
    if (s.start <= least && free(s.start / 2)) s.start = 0;
    if (size - s.end <= least && free((s.end + size) / 2)) s.end = size;
  }
  site.entrances = (structure.entrances ?? []).map((stop) => {
    let best = Infinity,
      match: { street: number; distance: number } | undefined;
    for (const [i, s] of streets.entries()) {
      if (
        s.segment !== stop.along ||
        (stop.side !== "centre" && s.side !== stop.side)
      )
        continue;
      const r = at(faced, i);
      if (stop.offset < r.stops[0] || stop.offset > r.stops[1]) continue;
      const [x, y] = move(
        r.a,
        r.axis,
        ((stop.offset - r.from) * r.size) / (r.to - r.from),
      );
      const centre: Point = [Math.round(x * 10) / 10, Math.round(y * 10) / 10];
      const origin = move(
        centre,
        left(r.axis),
        stop.side === "centre"
          ? 0
          : ((stop.side === "left" ? 1 : -1) * roads(s.segment).width) / 20,
      );
      const { p, axis } = at(sides, s.edge);
      const distance = Math.min(
        s.end,
        Math.max(s.start, dot(sub(origin, p), axis)),
      );
      if (
        shared.some(
          (w) => w.edge === s.edge && distance > w.start && distance < w.end,
        )
      )
        continue;
      const gap = length(sub(move(p, axis, distance), origin));
      if (
        gap < best ||
        (gap === best && match && s.edge < at(streets, match.street).edge)
      ) {
        best = gap;
        match = { street: i, distance };
      }
    }
    return {
      stop: { segment: stop.along, side: stop.side, offset: stop.offset / 10 },
      match,
    };
  });
  const front = streets[site.entrances[0]?.match?.street ?? 0];
  const back = front && at(sides, front.edge).axis;
  const depthAt = (
    { p, axis, size, out }: (typeof sides)[number],
    d: number,
  ) => {
    const origin = move(p, axis, d);
    let depth = Infinity;
    for (const [j, q] of plot.entries()) {
      const segment = edge(plot, j),
        run = length(segment),
        den = cross(out, segment);
      // Rounding can turn a wall a little from square to the sides of its lot.
      const askew = (depth: number) =>
        0.1 * roundingOf(axis) * (1 + depth / size);
      if (Math.abs(den) < 1e-8 + askew(run)) continue;
      const v = sub(q, origin),
        t = cross(v, out) / den,
        h = cross(v, segment) / den,
        slack = 1e-6 + askew(Math.max(0, h)) / run;
      if (t >= -slack && t <= 1 + slack && h >= -1e-6)
        depth = Math.min(depth, Math.max(0, h));
    }
    return Number.isFinite(depth) ? depth : 0;
  };
  // At a sharp corner, the side street also faces the rear wall, across the
  // yard. Leave the wall to the yard unless it has a street door or a shop.
  const used = new Set([
    ...site.entrances.map((e) => e.match && at(streets, e.match.street).edge),
    ...(site.establishments ?? []).map((e) => e.frontage?.edge),
  ]);
  const oblique = (s: Street, i: number) =>
    Math.abs(dot(at(sides, s.edge).axis, at(faced, i).axis)) < 0.99;
  const yards = sides.filter(
    (side) =>
      back &&
      dot(side.axis, back) < -0.99 &&
      homes.has(site.kind) &&
      !used.has(side.edge) &&
      !shared.some((s) => s.edge === side.edge) &&
      streets.every((s, i) => s.edge !== side.edge || oblique(s, i)) &&
      depthAt(side, side.size / 2) + 0.1 * roundingOf(side.axis) >= yardDepth,
  );
  const kept = streets.filter((s) => !yards.some((y) => y.edge === s.edge));
  for (const { match } of site.entrances)
    if (match) match.street = kept.indexOf(at(streets, match.street));
  site.streets = kept;
  const blank = { distance: [1.5, 1.5] as Point, above: 0 };
  for (const { edge, start, end } of kept)
    projections.push({ edge, start, end, ...blank });
  for (const side of sides) {
    const { p, axis, size, out, edge: i } = side;
    if (kept.some((s) => s.edge === i) || shared.some((s) => s.edge === i))
      continue;
    if (!back || dot(axis, back) >= -0.99) {
      projections.push({ ...blank, edge: i, start: 0, end: size });
      continue;
    }
    // Where the depth behind an end of the wall is zero, it changes at the
    // corners of the lot, or just inside a wall that ends on its side. Only the
    // stretches with land behind them face it.
    const margin = 0.1 * roundingOf(axis);
    const stops = [0, size];
    const ends = Math.min(depthAt(side, 0), depthAt(side, size)) <= 1e-6;
    for (const q of ends ? plot : []) {
      const d = dot(sub(q, p), axis),
        behind = dot(sub(q, p), out);
      const near = 1e-3 + margin * (1 + Math.max(0, behind) / size);
      if (behind >= -margin - 1e-6 && d > near && d < size - near)
        stops.push(d);
    }
    stops.sort((a, b) => a - b);
    const inner = ends ? margin || 1e-6 : 0;
    const depths = (d: number) => {
      const depth = depthAt(side, d);
      return depth <= 1e-3 ? 0 : depth;
    };
    const level = structure.courtLevel ?? (site.kind === "mill" ? -0.3 : 0);
    let face: Interval | undefined;
    for (const [k, end] of stops.entries()) {
      if (!k) continue;
      const start = at(stops, k - 1);
      const span = { edge: i, start, end };
      const distance: Point = [depths(start + inner), depths(end - inner)];
      if (!Math.max(...distance)) {
        projections.push({ ...blank, ...span });
        face = undefined;
        continue;
      }
      projections.push({ ...span, distance, above: level, ground: level });
      if (face) face.end = end;
      else {
        face = span;
        site.courtFaces ??= [];
        site.courtFaces.push(face);
      }
    }
  }
}

function towerFrame(tower: Tower, walls: Wall[]) {
  const walks: Point[] = [];
  for (const {
    line: [a, b],
  } of walls) {
    if (!on(a, b, tower.at)) continue;
    for (const p of [a, b]) {
      const d = sub(p, tower.at);
      if (length(d)) walks.push(unit(d));
    }
  }
  const [a, b] = walks;
  if (!a || !b || walks.length !== 2)
    throw Error(`Expected two wall walks at ${tower.id}`);
  if (dot(a, b) < -0.99999) return { axis: b };
  if (Math.abs(dot(a, b)) > 1e-6)
    throw Error(`Unsupported tower angle at ${tower.id}`);
  return { axis: cross(a, b) < 0 ? a : b, part: "corner-tower" };
}

/** Look at the middle of an area from far enough away to see all of it. */
function overview(
  points: Point[],
): [number, number, number, number, number, number] {
  const { x0, x1, y0, y1 } = bounds(points.length ? points : [[0, 0]]);
  const size = Math.max(20, (x1 - x0) / 10, (y1 - y0) / 10);
  return [(x0 + x1) / 20, 0, (y0 + y1) / 20, 0, size, size];
}

// Close the sides of a pond, from its water up to the ground.
function pondSides(ring: Point[], height: number) {
  const outline = anticlockwise(ring);
  const column = ([x, y]: Point): Vector[] => [
    [x, y, height],
    [x, y, grade],
  ];
  return outline.map((p, i) => ({
    surface: "ground",
    a: column(at(outline, i + 1)),
    b: column(p),
  }));
}

function riverEnds(rivers: Channel[]) {
  return rivers.flatMap((river) =>
    endWalls(
      river,
      rivers.filter((r) => r !== river),
    ).map(({ p, q, top }) => {
      const column = ([x, y]: Point, z: number): Vector[] => [
        [x, y, river.level],
        [x, y, Math.max(z, river.level)],
      ];
      return { surface: "ground", a: column(p, top[0]), b: column(q, top[1]) };
    }),
  );
}

/** Project a survey into a town. Report what the layout leaves out. */
export function project(
  fixture: Fixture,
  parts?: Package["parts"],
  report?: Report,
): Town {
  const { city, seeds, reservations, bands, blocks = [] } = fixture;
  const { ruleset = france, undressed } = fixture;
  const { layers, held } = align(fixture.layers);
  const node = byId(layers["street-nodes"]),
    segment = byId(layers["street-segments"]),
    parcel = byId(layers.parcels);
  const line = byId(linesOf(layers["street-segments"], node));
  const member = new Map(
    reservations.flatMap((r) =>
      Object.values(r.members).map((m) => [m.id, m] as const),
    ),
  );
  const buildings = layers.structures.filter(
    (s) =>
      !member.has(s.id) && s.kind !== "cemetery" && s.kind !== "market-place",
  );
  const boxes = buildings.map((structure) => ({
    structure,
    ...bounds(structure.footprint),
  }));
  const works: Work[] = [],
    sites: Site[] = [];
  const cover = (id: string, kind: string, ring: Point[], height: number) =>
    works.push({ id, kind, ring, height });
  for (const s of layers.structures) {
    const { id, kind } = s,
      ring = s.footprint.map(metres);
    if (kind === "cemetery" || kind === "market-place") {
      cover(id, kind, ring, 0.012);
      continue;
    }
    const form = ruleset.settlements.works.find((w) => w.id === kind)?.form;
    const seed = seeds[id];
    if (!form?.wall || !form.roof || !form.storeys || seed === undefined)
      throw Error(`Missing design ${id}`);
    const m = member.get(id);
    const site: Site = {
      id,
      kind,
      seed,
      wealthBand: bands?.[id],
      ring,
      height: s.height / 100,
      floor: m?.floor ?? s.floor ?? 0,
      wall: s.wall ?? form.wall.default,
      roof: s.roof ?? form.roof.default,
    };
    sites.push(site);
    if (m) {
      site.storeys = m.storeys;
      continue;
    }
    const lot = parcel(s.parcel);
    if (kind === "market-hall" && !undressed)
      cover(`${id}-paving`, "market-place", lot.ring.map(metres), 0.012);
    site.permitted = [amount(form.storeys.least), amount(form.storeys.most)];
    const box = bounds(s.footprint);
    const neighbours = boxes
      .filter(
        (b) =>
          b.structure.parcel === s.parcel ||
          (b.x1 >= box.x0 &&
            b.x0 <= box.x1 &&
            b.y1 >= box.y0 &&
            b.y0 <= box.y1),
      )
      .map((x) => x.structure);
    site.establishments = layers.establishments
      ?.filter((e) => e.structure === id)
      .map(({ id, kind, frontage }) => ({ id, kind, frontage }));
    projectLot(site, s, lot, segment, line, neighbours);
    for (const span of site.projections ?? []) {
      span.above += site.floor;
      if (span.ground !== undefined) span.ground += site.floor;
    }
  }
  const joints = new Map<
    string,
    { point: Point; radius: number; paved: boolean; count: number }
  >();
  for (const road of layers["street-segments"]) {
    if (road.surveyed) continue;
    for (const [i, { a, b, size, axis }] of line(road.id).pieces.entries()) {
      const width = road.width / 10,
        h = width / 2;
      const id = i ? `${road.id}-${i}` : road.id;
      if (road.works?.includes("bridge")) {
        works.push({
          id,
          kind: "bridge",
          position: [...move(a, axis, size / 2), 0.02],
          axis,
          length: size,
          width,
        });
      } else {
        const paved = road.works?.includes("paving"),
          normal = left(axis);
        for (const point of [a, b]) {
          const key = point.join(",");
          const joint = joints.get(key) ?? {
            point,
            radius: h,
            paved: false,
            count: 0,
          };
          joint.radius = Math.max(joint.radius, h);
          joint.paved ||= !!paved;
          joint.count++;
          joints.set(key, joint);
        }
        cover(
          id,
          paved ? "paving" : "earth",
          [
            move(a, normal, -h),
            move(b, normal, -h),
            move(b, normal, h),
            move(a, normal, h),
          ],
          paved ? 0.02 : 0.01,
        );
      }
    }
  }
  for (const [id, { point, radius, paved, count }] of joints) {
    if (count < 2) continue;
    const ring = Array.from({ length: 16 }, (_, i) =>
      move(
        point,
        [Math.cos((i * Math.PI) / 8), Math.sin((i * Math.PI) / 8)],
        radius,
      ),
    );
    cover(
      `junction-${id}`,
      paved ? "paving" : "earth",
      ring,
      paved ? 0.02 : 0.01,
    );
  }
  const settled = [
    ...layers.parcels.flatMap((p) => p.ring),
    ...layers["street-nodes"].map((n) => n.at),
    ...layers["street-segments"].flatMap((r) => r.via ?? []),
    ...layers.fortifications.flatMap((w) =>
      w.kind === "tower" ? [w.at] : w.kind === "town-wall" ? w.line : [],
    ),
    ...layers.water.flatMap((w) => (w.kind === "well" ? [w.at] : [])),
  ];
  // The ground reaches the ends of the rivers, but the view needs only the
  // town, because distant objects disappear in the fog.
  const points = [
    ...settled,
    ...layers.water.flatMap((w) => (w.kind === "river" ? w.line : [])),
  ];
  const {
    x0: west,
    x1: east,
    y0: south,
    y1: north,
  } = bounds(points.length ? points : [[0, 0]]);
  const size = Math.max(20, (east - west) / 10, (north - south) / 10);
  const pad = size * 2;
  const views: Town["views"] = Object.keys(fixture.views ?? {}).length
    ? fixture.views
    : { Overview: overview(settled.length ? settled : points) };
  const column = (x: number): [number, number, number][] => [
    [x, south / 10 - pad, grade],
    [x, north / 10 + pad, grade],
  ];
  const rivers: Channel[] = [];
  for (const w of layers.water) {
    if (w.kind === "well") {
      const point = metres(w.at);
      for (const site of sites)
        if (overlapsWell(site.ring, point))
          throw Error(`Well ${w.id} overlaps ${site.id}`);
      works.push({
        id: w.id,
        kind: w.kind,
        position: [...point, 0.02],
        axis: [1, 0],
      });
    } else {
      if (fixture.terrain) continue;
      const [a, b] = w.line.map(metres);
      if (!a || !b || !length(sub(b, a)) || w.width <= 0)
        throw Error(`Invalid river ${w.id}`);
      const normal = left(unit(sub(b, a))),
        h = w.width / 20;
      const ring = [
        move(a, normal, -h),
        move(b, normal, -h),
        move(b, normal, h),
        move(a, normal, h),
      ];
      const level = w.level ?? -1;
      works.push({ id: w.id, kind: "water", ring, height: level, banks: true });
      rivers.push({ ring, level });
    }
  }
  // A supplied terrain already has its own openings.
  const ponds = fixture.terrain
    ? []
    : (fixture.works ?? []).flatMap((w) =>
        "ring" in w && w.kind === "water" && !w.banks && w.height < grade
          ? [{ ring: w.ring, height: w.height }]
          : [],
      );
  const terrain =
    fixture.terrain ??
    (rivers.length || ponds.length
      ? [
          ...riverEnds(rivers),
          ...ponds.flatMap((p) => pondSides(p.ring, p.height)),
        ]
      : [
          {
            surface: "ground",
            a: column(west / 10 - pad),
            b: column(east / 10 + pad),
          },
        ]);
  if (rivers.length || ponds.length) {
    // Cut every channel and pond out of a single sheet, including its confluences.
    const x0 = west / 10 - pad,
      x1 = east / 10 + pad,
      y0 = south / 10 - pad,
      y1 = north / 10 + pad;
    let ground: Point[][] = [
      [
        [x0, y0],
        [x1, y0],
        [x1, y1],
        [x0, y1],
      ],
    ];
    for (const { ring } of rivers) ground = cut(ground, ring);
    for (const { ring } of ponds)
      for (const t of triangles(ring)) ground = cut(ground, anticlockwise(t));
    for (const [i, ring] of ground.entries())
      cover(`ground-${i}`, "ground", ring, grade);
  }
  const walls = layers.fortifications.filter(
    (w): w is Wall => w.kind === "town-wall",
  );
  for (const w of layers.fortifications) {
    if (w.kind === "tower")
      works.push({
        id: w.id,
        kind: w.kind,
        position: [...metres(w.at), 0],
        ...towerFrame(w, walls),
      });
    if (w.kind !== "town-wall") continue;
    const [x, y] = metres(w.line[0]),
      [u, v] = metres(w.line[1]),
      total = Math.hypot(u - x, v - y);
    const axis: Point = [(u - x) / total, (v - y) / total];
    const position = (d: number): [number, number, number] => [
      x + d * axis[0],
      y + d * axis[1],
      0,
    ];
    let start = 0;
    const stretch = (end: number) => {
      if (end <= start) throw Error(`Invalid wall opening ${w.id}`);
      works.push({
        id: `${w.id}-${Math.round(start * 100)}`,
        kind: w.kind,
        position: position((start + end) / 2),
        axis,
        length: end - start,
        width: w.width / 10,
      });
    };
    // The survey ends the curtain at the two gate tower axes, even if
    // the drawing of the gate is unavailable.
    const gates = layers.fortifications.filter(
      (g): g is Gate => g.kind === "gate" && g.on.along === w.id,
    );
    for (const gate of gates.sort((a, b) => a.on.offset - b.on.offset)) {
      const d = gate.on.offset / 10;
      stretch(d - 5.86);
      works.push({ id: gate.id, kind: gate.kind, position: position(d), axis });
      start = d + 5.86;
    }
    stretch(total);
  }
  for (const block of blocks)
    sites.push({ ...block, seed: 0, floor: 0, wall: "stone", roof: "" });
  if (undressed)
    for (const lot of layers.parcels)
      cover(`${lot.id}-ground`, "earth", lot.ring.map(metres), -0.01);
  const kinds = new Set([
    ...(fixture.plain ?? []),
    ...blocks.map((b) => b.kind),
  ]);
  const town: Town = {
    city,
    ruleset: ruleset.id,
    sites,
    works: [...works, ...(fixture.works ?? [])],
    views,
    markets: fixture.markets,
    plain: kinds.size ? [...kinds] : undefined,
    surfaces: fixture.surfaces,
    finishes:
      layers.finishes &&
      Object.fromEntries(layers.finishes.map((f) => [f.finish, f.factor])),
    terrain,
    reservations,
  };
  if (!undressed)
    dressTown(town, layers, fixture.walkStairs, parts, report, held);
  return town;
}
