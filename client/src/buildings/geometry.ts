import { ShapeUtils, Vector2 } from "three";
import type { Dimension, Point } from "./types";

export class Rejection extends Error {}
export function requireFit(
  condition: unknown,
  reason: string,
): asserts condition {
  if (!condition) throw new Rejection(reason);
}

export function at<T>(items: readonly T[], i: number): T {
  const item = items[((i % items.length) + items.length) % items.length];
  if (item === undefined) throw new Error("Empty sequence");
  return item;
}

/** The low 32 bits of `random::text_key`, the Rust code's key of a text. */
export function textWord(text: string) {
  let hash = 0xcbf29ce484222325n;
  for (const byte of new TextEncoder().encode(text))
    hash = BigInt.asUintN(64, (hash ^ BigInt(byte)) * 0x100000001b3n);
  hash = BigInt.asUintN(64, (hash ^ (hash >> 30n)) * 0xbf58476d1ce4e5b9n);
  hash = BigInt.asUintN(64, (hash ^ (hash >> 27n)) * 0x94d049bb133111ebn);
  return Number(BigInt.asUintN(32, hash ^ (hash >> 31n)));
}
export function word(
  seed: number,
  purpose: string,
  range?: number,
  edge?: number,
  storey?: number,
  bay?: number,
) {
  return textWord(
    [seed, range, edge, storey, bay, purpose].map((v) => v ?? "-").join("/"),
  );
}
export function draw(...key: Parameters<typeof word>) {
  return word(...key) / 2 ** 32;
}
export function weighted(weights: number[], u: number) {
  let target = u * weights.reduce((s, w) => s + w, 0);
  for (const [i, w] of weights.entries()) {
    target -= w;
    if (target < 0) return i;
  }
  throw new Rejection("Invalid weight vector");
}
export function bounds(d: Dimension): Point {
  return typeof d === "number" ? [d, d] : d;
}
export function sample(d: Dimension, u: number) {
  const [a, b] = bounds(d);
  return a + (b - a) * u;
}
export function clamp(n: number, low: number, high: number) {
  return Math.max(low, Math.min(n, high));
}
export function micro(n: number) {
  return Math.floor(n * 1e6 + 0.5);
}
/** Round to a micrometre, so that a limit gives the same answer at any angle. */
export function snap(n: number) {
  return micro(n) / 1e6;
}
export function cm(n: number) {
  return Math.floor(n * 100 + 0.5);
}
export function sub(a: Point, b: Point): Point {
  return [a[0] - b[0], a[1] - b[1]];
}
export function move(a: Point, b: Point, t: number): Point {
  return [a[0] + b[0] * t, a[1] + b[1] * t];
}
export function dot(a: Point, b: Point) {
  return a[0] * b[0] + a[1] * b[1];
}
export function cross(a: Point, b: Point) {
  return a[0] * b[1] - a[1] * b[0];
}
export function left(a: Point): Point {
  return [-a[1], a[0]];
}
export function length(v: Point) {
  return Math.hypot(...v);
}
export function unit(v: Point): Point {
  const n = length(v);
  return [v[0] / n, v[1] / n];
}
export function edge(ring: Point[], i: number) {
  return sub(at(ring, i + 1), at(ring, i));
}
export function turn(ring: Point[], i: number) {
  return cross(unit(edge(ring, i - 1)), unit(edge(ring, i)));
}
export function convex(ring: Point[]) {
  return ring.every((_, i) => turn(ring, i) >= -1e-10);
}
export function rectangle(ring: Point[]) {
  return (
    ring.length === 4 &&
    ring.every(
      (_, i) => Math.abs(dot(unit(edge(ring, i)), edge(ring, i + 1))) < 5e-7,
    )
  );
}
export function area(ring: Point[]) {
  const o = at(ring, 0);
  return (
    ring.reduce(
      (sum, p, i) => sum + cross(sub(p, o), sub(at(ring, i + 1), o)),
      0,
    ) / 2
  );
}
export function centre(ring: Point[]) {
  const o = at(ring, 0);
  let sum: Point = [0, 0];
  for (const [i, p] of ring.entries()) {
    const a = sub(p, o),
      b = sub(at(ring, i + 1), o);
    sum = move(sum, move(a, b, 1), cross(a, b));
  }
  return move(o, sum, 1 / (6 * area(ring)));
}
export function on(a: Point, b: Point, p: Point) {
  const delta = sub(b, a),
    v = sub(p, a);
  return micro(length(delta)) === 0
    ? micro(length(v)) === 0
    : micro(cross(unit(delta), v)) === 0 &&
        micro(dot(unit(delta), v)) >= 0 &&
        micro(dot(unit(delta), sub(p, b))) <= 0;
}
function side(a: Point, b: Point, p: Point) {
  return Math.sign(micro(cross(unit(sub(b, a)), sub(p, a))));
}
export function crosses(a: Point, b: Point, c: Point, d: Point) {
  return side(a, b, c) * side(a, b, d) < 0 && side(c, d, a) * side(c, d, b) < 0;
}
export function simple(ring: Point[]) {
  if (
    ring.length < 3 ||
    ring.some(
      (p, i) => !p.every(Number.isFinite) || micro(length(edge(ring, i))) === 0,
    ) ||
    Math.abs(area(ring)) < 1e-10
  )
    return false;
  return ring.every((a, i) => {
    const b = at(ring, i + 1);
    return ring.every(
      (c, j) =>
        j === i ||
        j === (i + 1) % ring.length ||
        (!on(a, b, c) && !crosses(a, b, c, at(ring, j + 1))),
    );
  });
}
export function inside(ring: Point[], p: Point, boundary = true) {
  let hit = false;
  for (const [i, a] of ring.entries()) {
    const b = at(ring, i + 1);
    if (on(a, b, p)) return boundary;
    if (
      a[1] > p[1] !== b[1] > p[1] &&
      a[0] + ((b[0] - a[0]) * (p[1] - a[1])) / (b[1] - a[1]) > p[0]
    )
      hit = !hit;
  }
  return hit;
}
export function triangles(ring: Point[]): Point[][] {
  return ShapeUtils.triangulateShape(
    ring.map((p) => new Vector2(...p)),
    [],
  ).map((indices) => indices.map((i) => at(ring, i)));
}
export function overlap(a: Point[], b: Point[]) {
  return (
    a.some((p, i) =>
      b.some((q, j) => crosses(p, at(a, i + 1), q, at(b, j + 1))),
    ) ||
    [a, b].some((r, i) => {
      const other = i === 0 ? b : a;
      return (
        r.some(
          (p, j) =>
            inside(other, p, false) ||
            inside(other, move(p, edge(r, j), 0.5), false),
        ) || triangles(r).some((t) => inside(other, centre(t), false))
      );
    })
  );
}
/** Intersect a convex polygon with the non-negative half-plane. */
export function clip(ring: Point[], f: (p: Point) => number) {
  const out: Point[] = [];
  for (const [i, a] of ring.entries()) {
    const b = at(ring, i + 1),
      u = f(a),
      v = f(b);
    if (u >= -1e-9) out.push(a);
    if ((u > 1e-9 && v < -1e-9) || (u < -1e-9 && v > 1e-9))
      out.push(move(a, sub(b, a), u / (u - v)));
  }
  return out;
}
/** Remove a convex anticlockwise hole from convex anticlockwise polygons. */
export function anticlockwise(ring: Point[]) {
  return area(ring) < 0 ? ring.slice().reverse() : ring;
}
export function cut(pieces: Point[][], hole: Point[]) {
  return pieces.flatMap((piece) => {
    const out: Point[][] = [];
    let rest = piece;
    for (const [i, p] of hole.entries()) {
      const axis = unit(edge(hole, i));
      const depth = (q: Point) => cross(axis, sub(q, p));
      const beyond = clip(rest, (q) => -depth(q));
      if (beyond.length > 2 && area(beyond) > 1e-9) out.push(beyond);
      rest = clip(rest, depth);
      if (rest.length < 3 || area(rest) < 1e-9) return [piece];
    }
    return out;
  });
}
export function frame(ring: Point[], x: Point) {
  const y = left(x),
    o = at(ring, 0);
  const xs = ring.map((p) => dot(sub(p, o), x)),
    ys = ring.map((p) => dot(sub(p, o), y));
  const minX = Math.min(...xs),
    minY = Math.min(...ys);
  const origin = move(move(o, x, minX), y, minY);
  return {
    x,
    y,
    origin,
    along: Math.max(...xs) - minX,
    across: Math.max(...ys) - minY,
    point: (u: number, v: number) => move(move(origin, x, u), y, v),
    u: (p: Point) => dot(sub(p, origin), x),
    v: (p: Point) => dot(sub(p, origin), y),
  };
}
