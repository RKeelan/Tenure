import {
  exit,
  fitGate,
  hit,
  panel,
  post,
  reach,
  walk,
  wellStep,
  type Gate,
  type Route,
  type Segment,
  type Well,
} from "./access";
import type { Point, Site } from "./buildings";
import {
  at,
  clip,
  dot,
  type frame,
  inside,
  left,
  length,
  move,
  snap,
  sub,
} from "./buildings/geometry";

// Candidate routes for a house whose parcel has no surveyed route. Each
// function lists them best first. The caller takes the first that fits and
// leaves the route out if none does.
export type Candidate = { route: Route; gates: Gate[] };

const gap = 0.6;
/** The nearest a lane can be to the rear boundary, beside a fence on it. */
export const shallowest = walk / 2 + panel + 0.01;

/** Wells behind a door, nearest first, and the ways to reach them. */
export function wellRoutes(
  lot: Point[],
  structure: string,
  door: Point,
  out: Point,
  wells: Well[],
): Candidate[] {
  return wells
    .map((well) => {
      const d = sub(well.point, door);
      return { well, depth: dot(d, out), aside: dot(d, left(out)) };
    })
    .filter(
      ({ well, depth, aside }) =>
        depth > 0 &&
        Math.abs(aside) < wellStep + walk / 2 &&
        inside(lot, well.point, false),
    )
    .sort((a, b) => a.depth - b.depth)
    .map(({ well, depth, aside }) => {
      // A door beside the apron needs only the step to the well.
      const path = [door];
      if (Math.hypot(depth, aside) > reach) {
        const approach = Math.min(2, Math.sqrt(reach ** 2 - aside ** 2) - 1e-6);
        path.push(move(door, out, depth - approach));
      }
      return { route: { structure, path, well: well.id }, gates: [] };
    });
}

/**
 * Distances from the rear boundary at which a lane can pass the wells, best
 * first. The lane runs between from and to along the boundary.
 */
export function laneDepths(
  box: ReturnType<typeof frame>,
  from: number,
  to: number,
  depth: number,
  wells: Well[],
) {
  const aside = wellStep + walk / 2 + 0.01;
  const options = wells.flatMap(({ point }) => {
    const u = box.u(point),
      v = box.v(point);
    return u > from - aside && u < to + aside
      ? [snap(v - aside), snap(v + aside)]
      : [];
  });
  return [2, ...options]
    .map((v) => Math.max(v, shallowest))
    .filter((v) => v <= depth - walk / 2 - 0.1)
    .sort((a, b) => Math.abs(a - 2) - Math.abs(b - 2));
}

/** Join a lane from any of the doors, then follow it to the well. */
export function laneRoutes(
  box: ReturnType<typeof frame>,
  structure: string,
  doors: Point[],
  v: number,
  end: Point,
  well: Well,
): Candidate[] {
  return doors.map((door) => {
    const path = [door, box.point(box.u(door), v)];
    if (length(sub(well.point, at(path, 1))) > reach) path.push(end);
    return { route: { structure, path, well: well.id }, gates: [] };
  });
}

/**
 * Go straight out from any of the doors. With gated, prefer a door whose
 * path has room for a gate in every fence it crosses. A path without gates
 * ends at the boundary, or short of the first building, well or fence.
 */
export function straightRoutes(
  lot: Point[],
  site: Site,
  sites: Site[],
  wells: Well[],
  fences: Segment[],
  doors: Point[],
  out: Point,
  gated: boolean,
): Candidate[] {
  const closed: Candidate[] = [],
    open: Candidate[] = [];
  const structure = site.id;
  for (const door of doors) {
    const rear = exit(lot, door, out);
    if (!rear) continue;
    const end = length(sub(rear, door));
    const limit = Math.min(
      buildingDistance(site, sites, door, out) - gap,
      wellDistance(wells, door, out),
    );
    const crossings = fences
      .flatMap((fence) => {
        const h = hit(door, out, fence);
        return h !== undefined && h <= end + 1e-6 ? [{ h, fence }] : [];
      })
      .sort((a, b) => a.h - b.h);
    if (gated && limit >= end) {
      const gates = crossings.map(({ h, fence }) =>
        fitGate(fence, move(door, out, h), out),
      );
      const fitted = gates.flatMap((g) => (typeof g === "string" ? [] : [g]));
      const last = fitted.at(-1);
      if (last && fitted.length === gates.length)
        closed.push({
          route: { structure, path: [door, rear], gate: last.at },
          gates: fitted,
        });
    }
    const clear = Math.min(limit, (crossings[0]?.h ?? Infinity) - post);
    // An oblique fence or boundary can need more room.
    const first = Math.min(clear, end);
    const stops = [first, first - post, first - 2 * post];
    for (const d of stops)
      if (snap(d) >= 0.5)
        open.push({
          route: {
            structure,
            path: [door, d === end ? rear : move(door, out, d)],
          },
          gates: [],
        });
  }
  return [...closed, ...open];
}

// Measure the whole width of the path, because a building can project
// into it without reaching the centre line.
function buildingDistance(site: Site, sites: Site[], door: Point, out: Point) {
  const side = left(out),
    half = walk / 2 - 1e-3;
  let depth = Infinity;
  for (const s of sites) {
    const across = (p: Point) => dot(sub(p, door), side);
    const strip = clip(
      clip(s.ring, (p) => half + across(p)),
      (p) => half - across(p),
    );
    for (const p of strip) {
      const h = dot(sub(p, door), out);
      // The wall around the door is at zero.
      if (h > (s === site ? 1e-6 : -1e-6)) depth = Math.min(depth, h);
    }
  }
  return depth;
}

function wellDistance(wells: Well[], door: Point, out: Point) {
  let depth = Infinity;
  for (const { point } of wells) {
    const d = sub(point, door),
      h = dot(d, out),
      aside = Math.max(0, Math.abs(dot(d, left(out))) - walk / 2);
    if (aside >= wellStep || h <= -wellStep) continue;
    depth = Math.min(depth, h - Math.sqrt(wellStep ** 2 - aside ** 2) - 0.01);
  }
  return depth;
}
