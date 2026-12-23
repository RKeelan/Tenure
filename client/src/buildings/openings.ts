import { type Swaps, swap } from "./finishes";
import { allowance, selects, type Side } from "./footprint";
import {
  at,
  clamp,
  draw,
  dot,
  micro,
  requireFit,
  sample,
  sub,
  weighted,
} from "./geometry";
import type { Floor, Range } from "./ranges";
import type { Catalogue, Gallery, Part, Row, Rule, Site } from "./types";

export interface Location {
  range: number;
  side: number;
  edge?: number;
  level: number;
  bay?: number;
}
export interface Opening extends Location {
  row: Row;
  part: string;
  centre: number;
  width: number;
  sill: number;
  head: number;
  out: number;
  entrance?: number;
  establishment?: string;
}
export interface Run {
  start: number;
  end: number;
  out: number;
}
export interface Balcony extends Location {
  spec: Gallery;
  bays: number;
  runs: Run[];
}
interface Target extends Location {
  row: Row;
  index: number;
  wall: Side;
  floor: Floor;
  original: Side;
  start: number;
  end: number;
}
export function resolvePart(catalogue: Catalogue, swaps: Swaps, name: string) {
  const id = swap(swaps.parts, name);
  const part = catalogue.parts[id];
  requireFit(part, `Unknown part ${id}`);
  return { id, part };
}
function fixedWidth(parts: Part[], height: number) {
  let width: number | undefined;
  for (const p of parts) {
    requireFit(
      p.stretch.includes("y") || micro(p.size[1]) === micro(height),
      "Fixed part height does not fit",
    );
    if (!p.stretch.includes("x")) {
      requireFit(
        width === undefined || micro(width) === micro(p.size[0]),
        "Incompatible fixed widths",
      );
      width = p.size[0];
    }
  }
  return width;
}
export function eligible(
  wall: Side,
  selector: Row["edge"],
  sill: number,
  clearance?: number,
) {
  const result: { edge?: number; start: number; end: number }[] = [];
  for (const span of wall.spans) {
    if (!selects(span, selector, sill, clearance)) continue;
    const last = result.at(-1);
    if (last && micro(last.end) === micro(span.start)) last.end = span.end;
    else result.push({ edge: span.edge, start: span.start, end: span.end });
  }
  return result;
}
function targets(ranges: Range[], rule: Rule) {
  const result: Target[] = [];
  for (const range of ranges)
    for (const floor of range.floors) {
      for (const [index, row] of (rule.rows ?? []).entries()) {
        if (
          row.storey === "upper"
            ? floor.level === 1
            : floor.level !== row.storey
        )
          continue;
        requireFit(
          row.head > row.sill && micro(row.head) <= micro(floor.height),
          "Opening outside storey",
        );
        for (const [side, wall] of floor.sides.entries()) {
          for (const span of eligible(
            wall,
            row.edge,
            floor.base + row.sill,
            row.clearance,
          ))
            result.push({
              ...span,
              range: range.index,
              side,
              level: floor.level,
              row,
              index,
              wall,
              floor,
              original: at(at(range.floors, 0).sides, side),
            });
        }
      }
    }
  return result;
}
function sameSide(a: Location, b: Location) {
  return a.range === b.range && a.side === b.side;
}
function overlaps(a: Opening, b: Target) {
  return (
    sameSide(a, b) &&
    a.level === b.level &&
    a.sill < b.row.head &&
    a.head > b.row.sill &&
    a.centre + a.width / 2 > b.start &&
    a.centre - a.width / 2 < b.end
  );
}
function opening(
  t: Target,
  part: string,
  x: number,
  width: number,
  out = 0,
): Opening {
  const { row, range, side, level } = t;
  const edge = t.wall.spans.find(
    (s) => micro(x) >= micro(s.start) && micro(x) <= micro(s.end),
  )?.edge;
  return {
    row,
    range,
    side,
    edge,
    level,
    part,
    centre: x,
    width,
    out,
    sill: row.sill,
    head: row.head,
  };
}
function courtDoor(t: Target) {
  return t.row.edge === "court" && t.level === 1 && t.row.sill === 0;
}

function reserve(site: Site, list: Target[], get: (id: string) => Part) {
  const doors: Opening[] = [];
  if (site.courtDoor) {
    for (const t of list.filter(courtDoor)) {
      const delta = sub(site.courtDoor, t.wall.a);
      const x = dot(delta, t.wall.axis);
      if (Math.abs(dot(delta, t.wall.out)) > 1e-5 || x < t.start || x > t.end)
        continue;
      const row = t.row;
      const parts = [get(row.part)];
      if (row.surround) parts.push(get(row.surround));
      const width =
        fixedWidth(parts, row.head) ?? Math.max(1, row.minimumWidth ?? 0);
      const margin = width / 2 + Math.max(row.pier, row.margin ?? 0);
      requireFit(
        !doors.length &&
          width >= (row.minimumWidth ?? 0) &&
          x >= t.start + margin - 1e-6 &&
          x <= t.end - margin + 1e-6,
        "Court door does not fit",
      );
      doors.push(opening(t, row.part, x, width));
    }
    requireFit(doors.length, "Missing court door");
  }
  for (const [entrance, { match }] of (site.entrances ?? []).entries()) {
    requireFit(match, "Unmatched entrance");
    const found: Opening[] = [];
    for (const t of list) {
      const r = t.row.reserve;
      if (!r || t.level !== 1) continue;
      for (const span of t.wall.spans) {
        if (span.street !== match.street || !span.offsets) continue;
        const [a, b] = span.offsets;
        const u = (match.distance - a) / (b - a);
        if (u < -1e-9 || u > 1 + 1e-9) continue;
        const x = span.start + u * (span.end - span.start);
        if (
          micro(x - r.width / 2) < micro(t.start) ||
          micro(x + r.width / 2) > micro(t.end)
        )
          continue;
        const fixed = fixedWidth([get(r.part)], t.row.head);
        requireFit(
          !fixed || micro(fixed) === micro(r.width),
          "Door width does not fit",
        );
        found.push({
          ...opening(t, r.part, x, r.width),
          edge: span.edge,
          entrance,
          sill: 0,
        });
        break;
      }
    }
    requireFit(found.length === 1, "Entrance needs exactly one reservation");
    const door = at(found, 0);
    for (const d of doors)
      if (sameSide(door, d))
        requireFit(
          micro(
            Math.abs(d.centre - door.centre) - (d.width + door.width) / 2,
          ) >= micro(Math.max(door.row.pier, d.row.pier)),
          "Conflicting required doors",
        );
    doors.push(door);
  }
  return doors;
}

function gallery(
  site: Site,
  t: Target,
  spec: Gallery,
  below: Opening[],
  u: number,
): Balcony {
  const start = t.start + spec.inset,
    end = t.end - spec.inset;
  const shops = below.filter((o) => o.row.shop && o.entrance === undefined);
  const bays = shops.filter(
    (o) => o.level === shops[0]?.level && o.row === shops[0]?.row,
  ).length;
  requireFit(bays && start < end, "Gallery needs shops below");
  const used = (p: Side["a"]) => dot(sub(p, t.original.a), t.original.out);
  const support = spec.support === "joists" ? t.floor.base - 0.16 : site.floor;
  const clearance = spec.support === "joists" ? spec.clearance : 0;
  requireFit(
    micro(
      allowance(site, t.wall, support, start, end, clearance, [
        used(t.wall.a),
        used(t.wall.b),
      ]),
    ) >= micro(spec.depth),
    "Gallery exceeds clearance",
  );
  if (spec.support === "piers")
    requireFit(
      micro(
        allowance(site, t.wall, t.floor.base, start, end, spec.clearance),
      ) >= micro(spec.depth),
      "Gallery exceeds clearance",
    );
  const choice = at(
    spec.choices,
    weighted(
      spec.choices.map((c) => c.weight),
      u,
    ),
  );
  let enclosed = choice.form === "open" ? 0 : bays,
    first = 0;
  if (choice.form === "partial") {
    requireFit(bays > 1, "Partial gallery needs two bays");
    enclosed = clamp(Math.round(bays * (choice.fraction ?? 0)), 1, bays - 1);
    first =
      choice.position === "left"
        ? 0
        : choice.position === "right"
          ? bays - enclosed
          : Math.floor((bays - enclosed) / 2);
  }
  const runs: Run[] = [];
  for (let i = 0; i < bays; i++) {
    const out = i >= first && i < first + enclosed ? spec.depth : 0;
    const next = start + ((i + 1) * (end - start)) / bays;
    const last = runs.at(-1);
    if (last && last.out === out) last.end = next;
    else runs.push({ start: last?.end ?? start, end: next, out });
  }
  return {
    range: t.range,
    side: t.side,
    edge: t.edge,
    level: t.level,
    spec,
    bays,
    runs,
  };
}

interface Free {
  start: number;
  end: number;
  left: number;
  right: number;
}
function freeRuns(t: Target, run: Run, blocked: Opening[]) {
  const pier = t.row.pier,
    margin = Math.max(pier, t.row.margin ?? 0, t.row.gallery?.margin ?? 0);
  let start = run.start,
    left = margin;
  const free: Free[] = [];
  for (const b of blocked.toSorted((a, b) => a.centre - b.centre)) {
    const first = b.centre - b.width / 2,
      last = first + b.width;
    if (last <= run.start || first >= run.end) continue;
    const gap = Math.max(b.row.pier, pier);
    if (first > start) free.push({ start, end: first, left, right: gap });
    start = Math.max(start, last);
    left = gap;
  }
  if (run.end > start) free.push({ start, end: run.end, left, right: margin });
  return free;
}
function allocate(free: Free[], count: number, total: number) {
  const shares = free.map(({ start, end }, i) => {
    const share = (count * (end - start)) / total;
    return { i, n: Math.floor(share), rest: share % 1 };
  });
  let remaining = count - shares.reduce((s, v) => s + v.n, 0);
  for (const s of shares.toSorted((a, b) => b.rest - a.rest || a.i - b.i))
    if (remaining-- > 0) s.n++;
  return shares;
}

function fill(
  t: Target,
  run: Run,
  blocked: Opening[],
  below: Opening[],
  spacing: number,
  get: (id: string) => Part,
) {
  const { row } = t;
  const free = freeRuns(t, run, blocked);
  const total = free.reduce((s, r) => s + r.end - r.start, 0);
  const parts = [get(row.part)];
  if (row.surround) parts.push(get(row.surround));
  const fixed = fixedWidth(parts, row.head - row.sill);
  const centres = row.align
    ? below
        .filter((o) => o.level === t.level - 1)
        .flatMap((o) => {
          const c = o.centre;
          return row.align === "below"
            ? [c]
            : [c - o.width / 4, c + o.width / 4];
        })
        .filter((x) => x >= run.start && x < run.end)
        .sort((a, b) => a - b)
    : undefined;
  let count =
    centres?.length ?? Math.max(0, Math.round((total - row.pier) / spacing));
  if (!centres)
    count = Math.min(
      count,
      Math.floor(
        total / Math.max(1e-6, (fixed ?? row.minimumWidth ?? 0) + row.pier),
      ),
    );
  for (; count > 0; count--) {
    const result: Opening[] = [];
    for (const { i, n } of allocate(free, count, total)) {
      const r = at(free, i);
      const aligned = centres?.filter((x) => x >= r.start && x <= r.end);
      const slots = aligned?.length ?? n;
      if (!slots) continue;
      const width =
        (r.end - r.start - r.left - r.right - (slots - 1) * row.pier) / slots;
      for (let j = 0; j < slots; j++) {
        const x =
          aligned?.[j] ?? r.start + r.left + width / 2 + j * (width + row.pier);
        const door = !result.length && !run.out && row.gallery?.door;
        const part = door || row.part;
        const size = door ? fixedWidth([get(door)], row.head) : fixed;
        const available = aligned
          ? Math.min(
              2 * (x - r.start - r.left),
              2 * (r.end - r.right - x),
              x - (aligned[j - 1] ?? -Infinity) - row.pier,
              (aligned[j + 1] ?? Infinity) - x - row.pier,
            )
          : width;
        const w = size ?? available;
        if (
          micro(w) <= 0 ||
          micro(w) > micro(available) ||
          micro(w) < micro(row.minimumWidth ?? 0)
        )
          break;
        const o = opening(t, part, x, w, run.out);
        if (door) o.sill = 0;
        result.push(o);
      }
    }
    if (result.length === count) return result;
    requireFit(!centres, "Aligned openings do not fit");
  }
  return [];
}
export function planOpenings(
  catalogue: Catalogue,
  site: Site,
  rule: Rule,
  ranges: Range[],
  swaps: Swaps,
) {
  const get = (id: string) => resolvePart(catalogue, swaps, id).part;
  const list = targets(ranges, rule);
  const openings = reserve(site, list, get),
    galleries: Balcony[] = [];
  for (const t of list) {
    if (site.courtDoor && courtDoor(t)) continue;
    const random = (purpose: string) =>
      draw(site.seed, `row.${t.index}.${purpose}`, t.range, t.edge, t.level);
    const spacing = sample(t.row.spacing, random("spacing"));
    const blocked = openings.filter((o) => overlaps(o, t));
    const below = openings
      .filter(
        (o) =>
          sameSide(o, t) &&
          o.level < t.level &&
          o.centre >= t.start &&
          o.centre <= t.end,
      )
      .sort((a, b) => b.level - a.level);
    let runs: Run[] = [{ start: t.start, end: t.end, out: 0 }];
    if (t.row.gallery) {
      const g = gallery(site, t, t.row.gallery, below, random("gallery"));
      galleries.push(g);
      runs = g.runs;
    }
    const added = runs.flatMap((run) =>
      fill(t, run, blocked, below, spacing, get),
    );
    requireFit(added.length >= (t.row.minimumCount ?? 0), "Too few openings");
    openings.push(...added);
  }
  const shops = openings.filter((o) => o.row.shop && o.entrance === undefined);
  const assignments = [...(site.establishments ?? [])].sort(
    (a, b) =>
      Number(!!b.frontage) - Number(!!a.frontage) || (a.id < b.id ? -1 : 1),
  );
  const nextBay = new Map<string, number>();
  for (const o of openings) {
    if (o.entrance !== undefined) continue;
    const key = [o.range, o.side, o.level, rule.rows?.indexOf(o.row)].join("/");
    o.bay = nextBay.get(key) ?? 0;
    nextBay.set(key, o.bay + 1);
  }
  for (const e of assignments) {
    const shop = shops.find(
      (o) =>
        !o.establishment &&
        (!e.frontage ||
          (o.edge === e.frontage.edge && o.bay === e.frontage.bay)),
    );
    if (shop) shop.establishment = e.id;
  }
  return { openings, galleries };
}
