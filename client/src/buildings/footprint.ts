import {
  area,
  at,
  clamp,
  clip,
  convex,
  cross,
  dot,
  draw,
  edge,
  frame,
  inside,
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
  turn,
  unit,
} from "./geometry";
import type { Edge, Interval, Point, Rule, Site, When } from "./types";

export interface Span {
  start: number;
  end: number;
  edge?: number;
  /** Original edge offsets in plan order. */
  offsets?: Point;
  neighbour?: number;
  shared?: boolean;
  top?: number;
  principal?: boolean;
  street?: number;
  court?: boolean;
  doorOnly?: boolean;
}
export interface Side {
  a: Point;
  b: Point;
  axis: Point;
  out: Point;
  length: number;
  spans: Span[];
}

function spansOnEdge(site: Site, i: number) {
  const total = length(edge(site.ring, i));
  const covers = (s: Interval, x: number) =>
    s.edge === i && s.start <= x && s.end >= x;
  const cuts = new Set([0, total]);
  for (const list of [
    site.streets,
    site.shared,
    site.courtFaces,
    site.projections,
  ])
    for (const s of list ?? [])
      if (s.edge === i) {
        cuts.add(clamp(s.start, 0, total));
        cuts.add(clamp(s.end, 0, total));
      }
  const spans: Span[] = [];
  const sorted = [...cuts].sort((a, b) => a - b);
  for (const [j, start] of sorted.entries()) {
    const end = sorted[j + 1];
    if (end === undefined || micro(end - start) <= 0) continue;
    const x = (start + end) / 2;
    const shared = site.shared?.find((s) => covers(s, x));
    const street = site.streets?.findIndex((s) => covers(s, x)) ?? -1;
    const court = site.courtFaces?.find((s) => covers(s, x));
    spans.push({
      start,
      end,
      edge: i,
      shared: !!shared,
      top: shared?.top,
      street: shared || street < 0 ? undefined : street,
      court: !!court,
      doorOnly: court?.doorOnly,
    });
  }
  return spans;
}

export function orient(site: Site) {
  const { ring } = site;
  requireFit(simple(ring), "Invalid footprint");
  requireFit(
    !site.courts?.some((c) => overlap(ring, c)),
    "Footprint overlaps a court",
  );
  const spans = ring.map((_, i) => spansOnEdge(site, i));
  const options: {
    edge: number;
    start: number;
    length: number;
    rank: number;
  }[] = [];
  for (const [i, list] of spans.entries()) {
    options.push({ edge: i, start: 0, length: length(edge(ring, i)), rank: 0 });
    let previous: (typeof options)[number] | undefined;
    for (const span of list) {
      if (span.shared) {
        previous = undefined;
        continue;
      }
      if (!previous) {
        previous = { edge: i, start: span.start, length: 0, rank: 1 };
        options.push(previous);
      }
      previous.length = span.end - previous.start;
    }
  }
  for (const [i, s] of (site.streets ?? []).entries()) {
    if (
      micro(s.end - s.start) > 0 &&
      spans[s.edge]?.some((v) => v.street === i)
    )
      options.push({
        edge: s.edge,
        start: s.start,
        length: s.end - s.start,
        rank: site.entrances?.some((e) => e.match?.street === i) ? 3 : 2,
      });
  }
  options.sort(
    (a, b) =>
      b.rank - a.rank ||
      micro(b.length) - micro(a.length) ||
      a.edge - b.edge ||
      a.start - b.start,
  );
  const principal = at(options, 0).edge;
  const reversed = area(ring) < 0;
  const vertices = reversed ? [...ring].reverse() : ring;
  const corners = vertices.filter(
    (_, i) => Math.abs(turn(vertices, i)) > 1e-10,
  );
  const start = corners.findIndex(
    (a, i) =>
      on(a, at(corners, i + 1), at(ring, principal)) &&
      on(a, at(corners, i + 1), at(ring, principal + 1)),
  );
  requireFit(start >= 0, "Missing principal side");
  const outline = corners.map((_, i) => at(corners, start + i));
  const front = unit(edge(outline, 0));
  const box = frame(outline, front);
  const quad = outline.length === 4 && convex(outline);
  return {
    site,
    spans,
    outline,
    front,
    box,
    quad,
    depth: quad
      ? Math.min(box.v(at(outline, 2)), box.v(at(outline, 3)))
      : undefined,
  };
}
export type Footprint = ReturnType<typeof orient>;

export function matches(f: Footprint, w: When = {}) {
  const { site, outline, box } = f;
  if (
    (w.wall && !w.wall.includes(site.wall)) ||
    (w.roof && !w.roof.includes(site.roof))
  )
    return false;
  if (w.party && (w.party === "any") !== f.spans.flat().some((s) => s.shared))
    return false;
  if (
    w.shape &&
    !{
      rectangle: rectangle(outline),
      "convex-quad": f.quad,
      convex: convex(outline),
      concave: !convex(outline),
    }[w.shape]
  )
    return false;
  const fits = (d: Point | undefined, x?: number) =>
    !d ||
    (x !== undefined && micro(x) >= micro(d[0]) && micro(x) <= micro(d[1]));
  return (
    fits(w.front, length(edge(outline, 0))) &&
    fits(w.depth, f.depth) &&
    fits(w.width, Math.min(box.along, box.across)) &&
    fits(w.length, Math.max(box.along, box.across)) &&
    fits(w.height, site.height)
  );
}

function original(f: Footprint, p: Point) {
  const { ring } = f.site;
  return ring.findIndex((a, i) => on(a, at(ring, i + 1), p));
}
function divide(f: Footprint, ring: Point[]): Point[][] {
  const i = ring.findIndex((_, j) => turn(ring, j) < -1e-10);
  if (i < 0) return [ring];
  const a = at(ring, i);
  const directions = [unit(edge(ring, i - 1)), unit(sub(a, at(ring, i + 1)))];
  const source = (v: Point) => original(f, move(a, v, -1e-5));
  directions.sort(
    (u, v) =>
      micro(Math.abs(dot(v, f.front))) - micro(Math.abs(dot(u, f.front))) ||
      source(u) - source(v),
  );
  for (const dir of directions) {
    let exit = Infinity,
      index = -1;
    for (const [j, b] of ring.entries()) {
      const d = edge(ring, j),
        den = cross(dir, d);
      if (Math.abs(den) < 1e-10) continue;
      const t = cross(sub(b, a), d) / den,
        u = cross(sub(b, a), dir) / den;
      if (micro(t) > 0 && u >= -1e-10 && u <= 1 + 1e-10 && t < exit) {
        index = j;
        exit = t;
      }
    }
    if (index < 0 || !inside(ring, move(a, dir, exit / 2), false)) continue;
    const b = move(a, dir, exit);
    const first: Point[] = [],
      second: Point[] = [];
    for (const [j, p] of ring.entries()) {
      const between = i < index ? j >= i && j <= index : j >= i || j <= index;
      if (j === i) second.push(p);
      (between ? first : second).push(p);
      if (j === index) {
        first.push(b);
        second.push(b);
      }
    }
    const pieces = [first, second]
      .map((r) => r.filter((_, j) => micro(length(edge(r, j))) > 0))
      .map((r) => r.filter((_, j) => Math.abs(turn(r, j)) > 1e-10));
    if (!pieces.every((r) => simple(r) && area(r) > 0)) continue;
    if (!inside(at(pieces, 0), move(at(ring, 0), edge(ring, 0), 1e-4)))
      pieces.reverse();
    return pieces.flatMap((p) => divide(f, p));
  }
  requireFit(false, "No interior cut at reflex vertex");
}

export function split(f: Footprint, rule: Rule) {
  if (rule.layout === "hall")
    requireFit(rectangle(f.outline), "Hall needs a rectangle");
  if (rule.layout === "ranges") {
    if (!convex(f.outline)) return divide(f, f.outline);
    const split = rule.ranges?.split;
    if (
      split &&
      f.depth !== undefined &&
      micro(f.depth) >= micro(split.minimumDepth)
    ) {
      const cut = clamp(
        f.depth * sample(split.fraction, draw(f.site.seed, "split.fraction")),
        ...split.front,
      );
      if (micro(f.depth - cut) >= micro(split.minimumRear))
        return [
          clip(f.outline, (p) => cut - f.box.v(p)),
          clip(f.outline, (p) => f.box.v(p) - cut),
        ];
    }
  }
  return [f.outline];
}

/** Re-intersect the finished partition with the source so later cuts split earlier seams too. */
export function sides(f: Footprint, rings: Point[][], range: number): Side[] {
  const ring = at(rings, range),
    source = f.site.ring;
  return ring.map((a, i) => {
    const b = at(ring, i + 1),
      axis = unit(edge(ring, i)),
      total = length(edge(ring, i));
    const cuts = new Set([0, total]);
    function cut(p: Point) {
      if (on(a, b, p)) cuts.add(clamp(dot(sub(p, a), axis), 0, total));
    }
    for (const p of rings.flat()) cut(p);
    for (const [j, list] of f.spans.entries()) {
      const v = unit(edge(source, j));
      for (const s of list) {
        cut(move(at(source, j), v, s.start));
        cut(move(at(source, j), v, s.end));
      }
    }
    const sorted = [...cuts].sort((x, y) => x - y),
      spans: Span[] = [];
    for (const [j, start] of sorted.entries()) {
      const end = sorted[j + 1];
      if (end === undefined || micro(end - start) <= 0) continue;
      const p = move(a, axis, (start + end) / 2),
        k = original(f, p);
      if (k < 0) {
        const neighbour = rings.findIndex(
          (r, n) => n !== range && r.some((q, l) => on(q, at(r, l + 1), p)),
        );
        requireFit(neighbour >= 0, "Unpaired range seam");
        spans.push({ start, end, neighbour });
      } else {
        const v = unit(edge(source, k));
        const offset = (x: number) =>
          dot(sub(move(a, axis, x), at(source, k)), v);
        const mid = offset((start + end) / 2);
        const span = at(f.spans, k).find((s) => s.start <= mid && mid <= s.end);
        requireFit(span, "Missing source interval");
        spans.push({
          ...span,
          start,
          end,
          offsets: [offset(start), offset(end)],
          principal: on(at(f.outline, 0), at(f.outline, 1), p),
        });
      }
    }
    return {
      a,
      b,
      axis,
      out: [axis[1], -axis[0]],
      length: total,
      spans,
    };
  });
}

export function selects(
  span: Span,
  selector: Edge,
  sill = -Infinity,
  clearance = 0,
) {
  if (span.neighbour !== undefined) return false;
  if (span.shared)
    return (
      selector === "shared" &&
      span.top !== undefined &&
      micro(sill - span.top) >= micro(clearance)
    );
  return (
    selector === "open" ||
    (selector === "street" && span.street !== undefined) ||
    (selector === "principal" && span.principal) ||
    (selector === "court" && span.court)
  );
}

export function allowance(
  site: Site,
  side: Side,
  z: number,
  start = 0,
  end = side.length,
  clearance = 0,
  used: Point = [0, 0],
  rate: Point = [1, 1],
) {
  let limit = Infinity;
  for (const s of side.spans) {
    const lo = Math.max(s.start, start),
      hi = Math.min(s.end, end);
    if (micro(hi - lo) <= 0) continue;
    if (!s.offsets || s.shared) return 0;
    const offset = (x: number) =>
      sample(s.offsets ?? 0, (x - s.start) / (s.end - s.start));
    const middle = offset((lo + hi) / 2);
    const rights = site.projections?.filter(
      (r) => r.edge === s.edge && r.start <= middle && middle <= r.end,
    );
    if (!rights?.length) return 0;
    for (const r of rights) {
      if (
        micro(z - r.above) < 0 ||
        micro(z - (r.ground ?? site.floor) - clearance) < 0
      )
        return 0;
      for (const x of [lo, hi]) {
        // Both the permitted distance and the moving edge are linear on this span.
        const available = sample(
          r.distance,
          (offset(x) - r.start) / (r.end - r.start),
        );
        const t = x / side.length;
        limit = Math.min(
          limit,
          (available - sample(used, t)) / sample(rate, t),
        );
      }
    }
  }
  return limit === Infinity ? 0 : limit;
}
