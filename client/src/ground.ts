import type { Point } from "./buildings";
import {
  area,
  at,
  clip,
  cross,
  cut,
  dot,
  edge,
  length,
  move,
  sub,
  unit,
} from "./buildings/geometry";

/** Elevation of level ground, just below the paving. */
export const grade = -0.04;

/** A straight river. The first and third sides of its ring are the bank crests. */
export interface Channel {
  ring: Point[];
  level: number;
}

/** The two banks of a channel, sloping from the crests to the waterline. */
export function banks({ ring, level }: Channel) {
  const [a, b, , d] = ring;
  if (!a || !b || !d) throw Error("Missing river corners");
  const across = sub(d, a),
    width = length(across);
  const normal = unit(across),
    run = Math.min(4, width / 3);
  return [-1, 1].map((side) => {
    const crest = side === 1 ? width : 0,
      toe = crest - side * run;
    const slope = [
      move(a, normal, Math.min(crest, toe)),
      move(b, normal, Math.min(crest, toe)),
      move(b, normal, Math.max(crest, toe)),
      move(a, normal, Math.max(crest, toe)),
    ];
    /** Zero at the crest and one at the waterline. */
    const fall = (p: Point) => Math.abs(dot(sub(p, a), normal) - crest) / run;
    const height = (p: Point) => grade + (level - grade) * fall(p);
    return { ring: slope, side, normal, run, fall, height };
  });
}

/** The banks and the water between them, which together cover a channel. */
function profile(channel: Channel) {
  const [low, high] = banks(channel);
  if (!low || !high) throw Error("Missing banks");
  const open = {
    ring: [
      at(low.ring, 3),
      at(low.ring, 2),
      at(high.ring, 1),
      at(high.ring, 0),
    ],
    height: () => channel.level,
  };
  return [low, open, high];
}

// Where channels overlap, the surface is the lowest of their profiles, so
// that the banks meet in a line instead of ending in the air.
export function openBanks(channel: Channel, others: Channel[]) {
  return banks(channel).map((bank) => {
    let pieces = [bank.ring];
    for (const other of others)
      pieces = pieces.flatMap((piece) => [
        ...cut([piece], other.ring),
        ...profile(other).flatMap(({ ring, height }) => {
          const lower = clip(
            within(piece, ring),
            (p) => height(p) - bank.height(p),
          );
          return lower.length > 2 && area(lower) > 1e-9 ? [lower] : [];
        }),
      ]);
    return { ...bank, pieces };
  });
}

/**
 * Areas where the water of a channel gives way to another. It stops where
 * the bank of a lower channel falls below it, and is drawn once where
 * channels are level.
 */
export function yielding(channel: Channel, channels: Channel[]) {
  const index = channels.indexOf(channel);
  return channels.flatMap((other, i) => {
    if (other === channel || other.level > channel.level) return [];
    if (other.level === channel.level) return i < index ? [other.ring] : [];
    const [a, b, , d] = other.ring;
    const [low] = banks(other);
    if (!a || !b || !d || !low) return [];
    const { normal, run } = low;
    // The distance from the crest at which the bank passes this water.
    const drop = (grade - channel.level) / (grade - other.level);
    const inset = run * Math.max(0, drop);
    const far = length(sub(d, a)) - inset;
    return [
      [
        move(a, normal, inset),
        move(b, normal, inset),
        move(b, normal, far),
        move(a, normal, far),
      ],
    ];
  });
}

/** Intersect two convex anticlockwise polygons. */
function within(piece: Point[], ring: Point[]) {
  return ring.reduce((rest, p, i) => {
    const axis = unit(edge(ring, i));
    return rest.length ? clip(rest, (q) => cross(axis, sub(q, p))) : rest;
  }, piece);
}

/**
 * Close a channel where its surveyed line stops. Each wall gives the top of
 * the ground beyond, which can be the bank or water of another channel.
 */
export function endWalls({ ring, level }: Channel, others: Channel[]) {
  if (level >= grade) return [];
  type Wall = { p: Point; q: Point; top: [number, number] };
  const ends: Wall[] = [
    { p: at(ring, 0), q: at(ring, 3), top: [grade, grade] },
    { p: at(ring, 2), q: at(ring, 1), top: [grade, grade] },
  ];
  return others
    .reduce(
      (walls, other) =>
        walls.flatMap(({ p, q, top: [s, t] }) => {
          const d = sub(q, p);
          const part = (from: number, to: number): Wall => ({
            p: move(p, d, from),
            q: move(p, d, to),
            top: [s + (t - s) * from, s + (t - s) * to],
          });
          const [from, to] = overlapSpan(p, q, other.ring);
          if (to <= from) return [part(0, 1)];
          const sides = profile(other).flatMap(({ ring, height }) => {
            const [u, v] = overlapSpan(p, q, ring);
            if (v <= u) return [];
            const wall = part(u, v);
            wall.top = [
              Math.min(wall.top[0], height(wall.p)),
              Math.min(wall.top[1], height(wall.q)),
            ];
            return [wall];
          });
          return [part(0, from), ...sides, part(to, 1)];
        }),
      ends,
    )
    .map(({ p, q, top: [s, t] }): Wall => {
      // Stop where the ground beyond falls below the water.
      const k = (level - s) / (t - s);
      if (s > level && t < level)
        return { p, q: move(p, sub(q, p), k), top: [s, level] };
      if (s < level && t > level)
        return { p: move(p, sub(q, p), k), q, top: [level, t] };
      return { p, q, top: [s, t] };
    })
    .filter(
      ({ p, q, top }) =>
        length(sub(q, p)) > 1e-3 && Math.max(...top) > level + 1e-6,
    );
}

/** The part of a segment inside a convex anticlockwise ring, from 0 to 1. */
function overlapSpan(a: Point, b: Point, ring: Point[]): [number, number] {
  const d = sub(b, a);
  let from = 0,
    to = 1;
  for (const [i, p] of ring.entries()) {
    const axis = unit(edge(ring, i));
    const start = cross(axis, sub(a, p)),
      rate = cross(axis, d);
    if (Math.abs(rate) < 1e-9) {
      if (start < -1e-6) return [0, 0];
    } else if (rate > 0) from = Math.max(from, -start / rate);
    else to = Math.min(to, -start / rate);
  }
  return [from, to];
}
