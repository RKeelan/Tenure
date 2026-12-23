import {
  bounds,
  meet,
  meeting,
  panel,
  post,
  rim,
  type Gate,
  type Segment,
  type Strip,
  type Well,
} from "./access";
import type { Point, Site } from "./buildings";
import {
  area,
  clip,
  dot,
  left,
  length,
  move,
  sub,
  triangles,
  unit,
} from "./buildings/geometry";
import { roundingOf } from "./align";
import type { Lot } from "./lots";
import type { outdoors } from "./outdoors";
import type { Report, Reserved } from "./routes";

type Span = [number, number];

/**
 * Openings in a fence, as distances along it. A path opens the fence only
 * where it crosses. Paths that pass too close beside it are listed apart.
 */
export function openings<T extends Strip>(
  line: Segment,
  paths: T[],
  touching: (path: T) => boolean = () => true,
) {
  const open: Span[] = [],
    tight: Span[] = [];
  for (const path of paths) {
    const m = meeting(path, line);
    if (!m) continue;
    if (m.how === "beside") tight.push([m.from, m.to]);
    else if (m.how === "crosses" || touching(path)) {
      const half = Math.max(post, (m.to - m.from) / 2 + 0.06),
        middle = (m.from + m.to) / 2;
      open.push([middle - half, middle + half]);
    }
  }
  return {
    open,
    tight: tight.filter(
      ([a, b]) => !open.some(([from, to]) => from <= a && to >= b),
    ),
  };
}

/** Lay the surveyed fences, then the inferred ones around them. */
export function layFences(
  lots: Lot[],
  sites: Site[],
  wells: Well[],
  reserved: Reserved[],
  gates: Gate[],
  place: ReturnType<typeof outdoors>["place"],
  report: Report,
) {
  const laid: { line: Segment; box: ReturnType<typeof bounds> }[] = [];
  const buildings = sites.map(({ ring }) => ({ ring, box: bounds(ring) }));

  function lay(line: Segment, kind: string, lot: string, surveyed: boolean) {
    const [a, b] = line,
      size = length(sub(b, a)),
      axis = unit(sub(b, a)),
      box = bounds(line, panel + rim);
    const along = (p: Point) => dot(sub(p, a), axis),
      across = (p: Point) => dot(sub(p, a), left(axis));
    const { open, tight } = openings(
      line,
      reserved.filter((r) => meet(r.box, box)),
      // A path that only ends at this line opens another lot's fence if it
      // has a gate there.
      (r) =>
        surveyed ||
        r.lot === lot ||
        gates.some(({ at: p }) => r.line.some((q) => length(sub(p, q)) < 1e-3)),
    );
    if (tight.length) report(lot, "Fence left out beside a path");
    const gaps = [...open, ...tight];
    // Rounding can part two records of one slanted boundary.
    const same = Math.max(0.05, 0.11 * roundingOf(axis));
    for (const other of laid) {
      if (!meet(other.box, box)) continue;
      if (other.line.some((p) => Math.abs(across(p)) >= same)) continue;
      const [p, q] = other.line;
      gaps.push([Math.min(along(p), along(q)), Math.max(along(p), along(q))]);
    }
    if (!surveyed) {
      for (const { ring, box: around } of buildings)
        if (meet(around, box))
          for (const triangle of triangles(ring)) {
            const part = clip(
              clip(triangle, (p) => panel + across(p)),
              (p) => panel - across(p),
            );
            if (part.length < 3 || Math.abs(area(part)) < 1e-6) continue;
            const span = part.map(along);
            gaps.push([Math.min(...span), Math.max(...span)]);
          }
      // Keep clear of the wells, and of the opening of any gate beside it.
      for (const { point, r } of [
        ...wells.map((w) => ({ point: w.point, r: rim + panel })),
        ...gates.map((g) => ({ point: g.at, r: post })),
      ]) {
        const d = Math.abs(across(point));
        if (d >= r - 1e-6) continue;
        const half = Math.sqrt(r ** 2 - d ** 2);
        gaps.push([along(point) - half, along(point) + half]);
      }
    }
    laid.push({ line, box: bounds(line, panel) });
    let start = 0;
    gaps.sort((p, q) => p[0] - q[0]);
    for (const [from, to] of [...gaps, [size, size] as Span]) {
      const end = Math.min(from, size);
      if (end - start > 0.1 + 1e-6) {
        const n = Math.ceil((end - start) / 2 - 1e-6),
          half = (end - start) / (2 * n);
        for (let i = 0; i < n; i++)
          place(kind, move(a, axis, start + (2 * i + 1) * half), axis, [
            half,
            1,
            1,
          ]);
        place("end-post", move(a, axis, end), axis);
      }
      start = Math.max(start, to);
    }
  }

  for (const { lot, survey } of lots)
    for (const [a, b] of survey.fences ?? []) {
      const line: Segment = [
        [a[0] / 10, a[1] / 10],
        [b[0] / 10, b[1] / 10],
      ];
      if (length(sub(line[1], line[0])) > 1e-6)
        lay(line, "fence", lot.id, true);
    }
  for (const { lot, fences } of lots)
    for (const { line, kind } of fences) lay(line, kind, lot.id, false);
}
