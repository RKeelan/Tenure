import type { Swaps } from "./finishes";
import { allowance, type Footprint, type Side } from "./footprint";
import {
  at,
  centre,
  cross,
  dot,
  inside,
  length,
  micro,
  move,
  requireFit,
  sub,
  unit,
} from "./geometry";
import { eligible, type Location, type Opening, resolvePart } from "./openings";
import { type Range, roofHeight } from "./ranges";
import type { Catalogue, Placement, Point, Rule, Vector } from "./types";

export interface Attachment extends Location {
  role: string;
  id: string;
  position: Vector;
  axis: Point;
  scale: Vector;
  opening?: Opening;
  /** Roof contact around the part's clearance box, split at slope changes. */
  flashing?: Vector[];
}
interface Anchor extends Location {
  point: Point;
  z: number;
  axis: Point;
  wall?: Side;
  line?: [Point, Point];
}
export function wallPoint(wall: Side, x: number, out = 0) {
  return move(move(wall.a, wall.axis, x), wall.out, out);
}

function contact(r: Range, corners: Point[]): Vector[] {
  const points: Vector[] = [];
  for (const [i, p] of corners.entries()) {
    const d = sub(at(corners, i + 1), p);
    const stops = [0, 1];
    for (const face of r.roof.faces)
      for (const [j, q] of face.entries()) {
        const v = sub(at(face, j + 1), q),
          den = cross(d, v);
        if (Math.abs(den) < 1e-10) continue;
        const t = cross(sub(q, p), v) / den,
          u = cross(sub(q, p), d) / den;
        if (t > 0 && t < 1 && u >= 0 && u <= 1) stops.push(t);
      }
    stops.sort((a, b) => a - b);
    for (let k = 1; k < stops.length; k++) {
      const a = at(stops, k - 1),
        b = at(stops, k);
      if (b - a < 1e-9) continue;
      requireFit(
        r.roof.faces.some((face) => inside(face, move(p, d, (a + b) / 2))),
        "Part extends beyond roof",
      );
      const q = move(p, d, a);
      points.push([...q, roofHeight(r.roof, q)]);
    }
  }
  return points;
}
export function planParts(
  catalogue: Catalogue,
  f: Footprint,
  rule: Rule,
  ranges: Range[],
  openings: Opening[],
  swaps: Swaps,
) {
  const { site } = f;
  const result: Attachment[] = [];
  function place(anchor: Anchor, p: Placement, role: string, o?: Opening) {
    const { part, id } = resolvePart(catalogue, swaps, p.part);
    const { point, z, axis, wall, range, side, level, edge, bay } = anchor;
    const r = at(ranges, range);
    const [along, up, out] = p.offset ?? [0, 0, 0];
    const normal: Point = [axis[1], -axis[0]];
    const pos = move(move(point, axis, along), normal, out);
    const scale: Vector = [1, 1, 1];
    if (o) {
      scale[0] = o.width / part.size[0];
      scale[1] = (o.head - o.sill) / part.size[1];
    } else if (p.at === "bay-boundary" && part.stretch.includes("y"))
      scale[1] = at(r.floors, level - 1).height / part.size[1];
    let height = z + up;
    if (p.at === "roof" || p.at === "ridge") {
      requireFit(
        inside(r.roof.ring, pos) &&
          r.roof.faces.some((face) => inside(face, pos)),
        "Anchor outside roof",
      );
      height = roofHeight(r.roof, pos) + up;
    } else if (p.at === "ground")
      requireFit(inside(at(r.floors, 0).ring, pos), "Anchor outside footprint");
    const [lo, hi] = part.clearance;
    let flashing: Vector[] | undefined;
    if (p.at === "roof" || p.at === "ridge") {
      const corner = (x: number, y: number) =>
        move(move(pos, axis, x), normal, y);
      const path = contact(r, [
        corner(lo[0], hi[2]),
        corner(hi[0], hi[2]),
        corner(hi[0], lo[2]),
        corner(lo[0], lo[2]),
      ]);
      if (lo[1] + up <= 0 && hi[1] + up > 0) flashing = path;
    }
    if (wall) {
      const x = dot(sub(pos, wall.a), wall.axis);
      const start = x + lo[0] * scale[0],
        end = x + hi[0] * scale[0];
      requireFit(
        micro(start) >= 0 && micro(end) <= micro(wall.length),
        "Part outside wall",
      );
      const depth = dot(sub(pos, wall.a), wall.out) + hi[2] * scale[2];
      if (depth > 0) {
        const original = at(at(r.floors, 0).sides, side);
        const used = (p: Point) => dot(sub(p, original.a), original.out);
        const limit = allowance(
          site,
          wall,
          height + lo[1] * scale[1],
          start,
          end,
          0,
          [used(wall.a), used(wall.b)],
        );
        requireFit(
          micro(depth * dot(wall.out, original.out)) <= micro(limit),
          "Part exceeds projection limit",
        );
      }
    }
    result.push({
      range,
      side,
      level,
      edge,
      bay,
      role,
      id,
      position: [...pos, height],
      axis,
      scale,
      opening: o,
      flashing,
    });
  }
  function openingAnchor(o: Opening): Anchor {
    const floor = at(at(ranges, o.range).floors, o.level - 1);
    const wall = at(floor.sides, o.side);
    return {
      ...o,
      wall,
      point: wallPoint(wall, o.centre, o.out),
      axis: wall.axis,
      z: floor.base + o.sill,
    };
  }
  for (const o of openings) {
    const a = openingAnchor(o);
    place(
      a,
      { at: "opening", part: o.part },
      o.entrance !== undefined ? "entrance" : o.row.shop ? "shop" : "opening",
      o,
    );
    if (o.row.surround && o.entrance === undefined)
      place(a, { at: "opening", part: o.row.surround }, "surround", o);
  }
  function anchors(p: Placement, r: Range, shop?: Opening): Anchor[] {
    const result: Anchor[] = [];
    const range = r.index;
    const matches = (level: number) =>
      !p.storey || (p.storey === "upper" ? level > 1 : p.storey === level);
    const root = { range, axis: f.front, side: 0, level: 1, z: site.floor };
    if (p.at === "ground" || p.at === "roof" || p.at === "ridge") {
      const level = p.at === "ground" ? 1 : r.floors.length;
      if (!matches(level)) return [];
      const line = p.at === "ridge" ? r.roof.ridge : undefined;
      if (p.at === "ridge") requireFit(line, "Roof has no ridge");
      const point = line
        ? move(line[0], sub(line[1], line[0]), 0.5)
        : centre(at(r.floors, 0).ring);
      return [{ ...root, level, point, line }];
    }
    if (p.at === "shop" || p.at === "opening") {
      for (const o of shop ? [shop] : openings) {
        if (
          o.range !== range ||
          !matches(o.level) ||
          (p.at === "shop" && (!o.row.shop || o.entrance !== undefined))
        )
          continue;
        const a = openingAnchor(o);
        if (
          p.edge &&
          a.wall &&
          !eligible(a.wall, p.edge, a.z).some(
            (s) => s.start <= o.centre && o.centre <= s.end,
          )
        )
          continue;
        result.push(a);
      }
      return result;
    }
    for (const floor of r.floors) {
      const { level, base: z } = floor;
      if (!matches(level) || (p.at === "eave" && floor !== r.floors.at(-1)))
        continue;
      if (r.hall && (p.at === "bay-boundary" || p.at === "bay")) {
        const n = r.hall.count;
        for (const [side, [a, b]] of r.hall.rows.entries()) {
          const axis = unit(sub(b, a));
          for (let bay = 0; bay < (p.at === "bay" ? n : n + 1); bay++) {
            const t = (bay + (p.at === "bay" ? 0.5 : 0)) / n;
            result.push({
              range,
              level,
              side,
              bay,
              axis,
              z,
              point: move(a, sub(b, a), t),
            });
          }
        }
        continue;
      }
      for (const [side, wall] of floor.sides.entries()) {
        const selector = p.edge ?? (p.at === "storey" ? "principal" : "open");
        const free =
          selector === "court"
            ? { ...wall, spans: wall.spans.filter((s) => !s.doorOnly) }
            : wall;
        for (const { start, end, edge } of eligible(free, selector, z)) {
          const a = wallPoint(wall, start),
            b = wallPoint(wall, end);
          const common = { range, side, level, wall, edge, axis: wall.axis, z };
          if (p.at === "bay" || p.at === "bay-boundary") {
            const row = openings.filter(
              (o) =>
                o.range === range &&
                o.side === side &&
                o.level === level &&
                o.centre >= start &&
                o.centre <= end,
            );
            if (!row.length) continue;
            const xs = row.map((o) => o.centre).sort((a, b) => a - b);
            const points =
              p.at === "bay"
                ? xs
                : [
                    start,
                    ...xs.slice(1).map((x, i) => (x + at(xs, i)) / 2),
                    end,
                  ];
            for (const [bay, x] of points.entries())
              result.push({ ...common, bay, point: wallPoint(wall, x) });
          } else {
            const point = wallPoint(wall, (start + end) / 2);
            result.push({
              ...common,
              point,
              line: [a, b],
              z: p.at === "eave" ? roofHeight(r.roof, point) : z,
            });
          }
        }
      }
    }
    return result;
  }
  function apply(p: Placement, r: Range, shop?: Opening) {
    for (const anchor of anchors(p, r, shop)) {
      if (!anchor.line || !p.spacing) {
        place(anchor, p, p.at);
        continue;
      }
      const [a, b] = anchor.line;
      const n = Math.max(1, Math.round(length(sub(b, a)) / p.spacing));
      for (let bay = 0; bay < n; bay++) {
        const point = move(a, sub(b, a), (bay + 0.5) / n);
        place(
          {
            ...anchor,
            bay,
            point,
            z: p.at === "eave" ? roofHeight(r.roof, point) : anchor.z,
          },
          p,
          p.at,
        );
      }
    }
  }
  for (const r of ranges) for (const p of rule.placements ?? []) apply(p, r);
  for (const o of openings) {
    if (!o.establishment) continue;
    const e = site.establishments?.find((e) => e.id === o.establishment);
    if (e)
      for (const p of rule.fittings?.[e.kind] ?? [])
        apply(p, at(ranges, o.range), o);
  }
  if (site.fire)
    for (const r of ranges)
      for (const p of rule.states?.fire ?? []) apply(p, r);
  return result;
}
