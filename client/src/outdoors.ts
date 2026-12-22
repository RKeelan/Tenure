import type { Point, Vector } from "./buildings";
import {
  anticlockwise,
  cut,
  left,
  unit,
  sub,
  move,
  overlap,
  triangles,
} from "./buildings/geometry";
import type { Work } from "./town";
/**
 * Add outdoor works to a list. Their numbers begin after the given count.
 * Patches of ground have openings for the ponds.
 */
export function outdoors(works: Work[], count = 0, ponds: Point[][] = []) {
  const east: Point = [1, 0];
  function place(
    part: string,
    point: Point,
    axis: Point = east,
    scale?: Vector,
    height = 0,
    market?: string,
  ) {
    works.push({
      id: `${part}-${count + works.length}`,
      kind: "decoration",
      part,
      position: [...point, height],
      axis,
      scale,
      market,
    });
  }
  function patch(kind: string, ring: Point[], height: number) {
    const holes = ponds.filter((pond) => overlap(pond, ring));
    let pieces = holes.length ? triangles(ring).map(anticlockwise) : [ring];
    for (const t of holes.flatMap(triangles))
      pieces = cut(pieces, anticlockwise(t));
    for (const ring of pieces)
      works.push({ id: `${kind}-${count + works.length}`, kind, ring, height });
  }
  function strip(a: Point, b: Point, width: number, height: number) {
    patch("earth", corridor(a, b, width), height);
  }
  return { place, strip, patch };
}
export function corridor(a: Point, b: Point, width: number): Point[] {
  const n = left(unit(sub(b, a)));
  return [
    move(a, n, -width / 2),
    move(b, n, -width / 2),
    move(b, n, width / 2),
    move(a, n, width / 2),
  ];
}
