import { bounds, meet } from "./access";
import type { Point } from "./buildings";
import {
  at,
  cross,
  dot,
  length,
  move,
  on as touches,
  simple,
  sub,
  unit,
} from "./buildings/geometry";
import type { Fixture } from "./project";

type Layers = Fixture["layers"];
type Side = { a: Point; b: Point; axis: Point; size: number };

/**
 * How far rounding to decimetres can move a point from a line, in decimetres.
 * Points and lines along the axes are exact.
 */
export const roundingOf = ([x, y]: Point) =>
  Math.min(Math.abs(x), Math.abs(y)) < 1e-9 ? 0 : Math.abs(x) + Math.abs(y);
/** Whether a corner is at whole decimetres. Any other is exact. */
const rounded = (p: Point) => p.every(Number.isInteger);
/** The most that a corner moves: twice what rounding can part two lines. */
const most = 2.9;
const same = (p: Point, q: Point) => p[0] === q[0] && p[1] === q[1];
const sidesOf = (ring: Point[]): Side[] =>
  ring.flatMap((a, i) => {
    const b = at(ring, i + 1),
      d = sub(b, a);
    return same(a, b) ? [] : [{ a, b, axis: unit(d), size: length(d) }];
  });
const across = ({ a, axis }: Side, p: Point) => cross(axis, sub(p, a));
const near = (side: Side, p: Point) =>
  Math.abs(across(side, p)) <= roundingOf(side.axis) + 1e-6;
/** Distances along a side to the ends of the part that another runs beside. */
function overlap(side: Side, { a, b }: { a: Point; b: Point }): Point {
  const [p, q] = [a, b].map((p) => dot(sub(p, side.a), side.axis)) as Point;
  return [Math.max(0, Math.min(p, q)), Math.min(side.size, Math.max(p, q))];
}
const beside = (side: Side, other: { a: Point; b: Point }) => {
  const [from, to] = overlap(side, other);
  return to - from > 1.5;
};

/** Whether two sides run along one line where they are beside each other. */
function coincide(s: Side, t: Side) {
  return (
    beside(s, t) &&
    overlap(s, t).every((d) => near(t, move(s.a, s.axis, d))) &&
    overlap(t, s).every((d) => near(s, move(t.a, t.axis, d)))
  );
}
/** Compare sides by length, then by position, whichever way they run. */
function longer(s: Side, t: Side) {
  if (Math.abs(s.size - t.size) > 1e-9) return s.size > t.size;
  const [p, q] = [s, t].map(({ a, b }) => [a, b].sort(byPlace).flat());
  const i = p?.findIndex((n, k) => n !== q?.[k]) ?? -1;
  return i >= 0 && (p?.[i] ?? 0) > (q?.[i] ?? 0);
}
const byPlace = (p: Point, q: Point) => p[0] - q[0] || p[1] - q[1];

/**
 * Put the walls of buildings back on the sides of their lots. Corners are at
 * whole decimetres, so a wall on a slanted side can be up to 14 cm from it in
 * the record. Only buildings move, and only by what rounding explains, so that
 * walls can be compared with lots and with each other exactly. The result also
 * says which walls of each moved building are on a side of its lot.
 */
export function align(layers: Layers) {
  const held = new Map<string, boolean[]>();
  const lots = layers.parcels.map(({ id, ring, routes, fences }) => ({
    id,
    box: bounds(ring, 2),
    sides: sidesOf(ring),
    surveyed: [
      ...(routes ?? []).flatMap((r) => r.path),
      ...(fences ?? []).flat(),
    ],
  }));
  const byId = new Map(lots.map((lot) => [lot.id, lot]));
  /**
   * The line for a wall on a side of its lot. Where the corner of one lot is
   * partway along the side of another, their sides are recorded a little apart.
   * The houses on both take the longer of the two sides between them.
   */
  function lineFor(wall: Side, side: Side, around: Side[]) {
    const facing = ({ axis }: Side) => dot(axis, side.axis) < 0;
    const run = (t: Side) => {
      const [from, to] = overlap(wall, t);
      return to - from;
    };
    const [opposite] = around
      .filter((t) => facing(t) && beside(wall, t) && coincide(side, t))
      .sort((s, t) => run(t) - run(s) || (longer(s, t) ? -1 : 1));
    return opposite && longer(opposite, side) ? opposite : side;
  }
  const structures = layers.structures.map((structure) => {
    const { footprint } = structure;
    const lot = byId.get(structure.parcel);
    if (!lot?.sides.some((s) => roundingOf(s.axis))) return structure;
    if (![...footprint, ...lot.sides.map((s) => s.a)].every(rounded))
      return structure;
    const { sides, box, surveyed } = lot;
    const walls = sidesOf(footprint);
    if (walls.length !== footprint.length) return structure;
    const fits = (wall: Side, side: Side) =>
      dot(wall.axis, side.axis) > 0 &&
      beside(side, wall) &&
      near(side, wall.a) &&
      near(side, wall.b);
    const apart = (wall: Side, side: Side) =>
      Math.abs(across(side, wall.a) + across(side, wall.b));
    // A corner that a building shares with its lot is recorded at the same
    // point. If the points differ, only the nearer wall is on its side.
    const loose = (i: number, j: number) =>
      [-1, 1].some((step) => {
        const [wall, side] = [at(walls, i), at(sides, j)];
        const [next, other] = [at(walls, i + step), at(sides, j + step)];
        const [p, q] = step < 0 ? [wall.a, side.a] : [wall.b, side.b];
        return (
          !same(p, q) &&
          length(sub(p, q)) < 3 &&
          fits(next, other) &&
          apart(wall, side) >= apart(next, other)
        );
      });
    const on = walls.map((wall, i) =>
      sides.find((side, j) => fits(wall, side) && !loose(i, j)),
    );
    if (!on.some(Boolean)) return structure;
    const around = lots
      .filter((other) => meet(other.box, box))
      .flatMap((other) => other.sides);
    const lines = walls.map((wall, i) => {
      const side = on[i];
      return side && lineFor(wall, side, around);
    });
    const moved = footprint.map((p, i): Point => {
      const [before, after] = [lines.at(i - 1), lines[i]];
      const line = after ?? before;
      if (!line) return p;
      const onto = move(line.a, line.axis, dot(sub(p, line.a), line.axis));
      if (!before || !after) return onto;
      if ([before, after].every((s) => Math.abs(across(s, p)) < 1e-9)) return p;
      const den = cross(before.axis, after.axis);
      if (Math.abs(den) < 1e-9) return onto;
      const t = cross(sub(after.a, before.a), after.axis) / den;
      const corner = move(before.a, before.axis, t);
      // Lines that meet at a sharp angle can meet far from the corner.
      return length(sub(corner, p)) < most ? corner : onto;
    });
    const kept =
      simple(moved) &&
      moved.every((p, i) => length(sub(p, at(footprint, i))) < most) &&
      walls.every(
        ({ axis }, i) => dot(axis, sub(at(moved, i + 1), at(moved, i))) > 0,
      );
    // A surveyed path, gate or fence that touches a wall keeps it in place.
    const shifts = moved.map((p, i) => length(sub(p, at(footprint, i))) > 1e-6);
    const pinned = walls.some(
      ({ a, b }, i) =>
        (shifts[i] || at(shifts, i + 1)) &&
        surveyed.some((p) => touches(a, b, p)),
    );
    if (!kept || pinned) return structure;
    held.set(structure.id, on.map(Boolean));
    return { ...structure, footprint: moved };
  });
  return { layers: { ...layers, structures }, held };
}
