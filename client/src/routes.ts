import {
  bounds,
  fitGate,
  fitRoute,
  hits,
  type Fit,
  type Gate,
  type Route,
  type Segment,
  type Strip,
  type Well,
} from "./access";
import type { Point } from "./buildings";
import {
  at,
  cross,
  edge,
  move,
  on,
  snap,
  sub,
  unit,
} from "./buildings/geometry";
import { openings } from "./fences";
import {
  laneRoutes,
  straightRoutes,
  wellRoutes,
  type Candidate,
} from "./infer";
import { gardenPath, streetDoors, type Home, type Lot } from "./lots";
import type { outdoors } from "./outdoors";

/** Receives what preparation left out, and why. The owner is a lot or a work. */
export type Report = (owner: string, message: string) => void;
/** An area to keep clear. A lane belongs to no single lot. */
export type Reserved = Strip & {
  lot?: string;
  box: ReturnType<typeof bounds>;
};

const metres = ([x, y]: Point): Point => [x / 10, y / 10];
// Offsets from the middle of a court face to try for an inferred door.
const shifts = [0, 0.8, -0.8, 1.6, -1.6, 2.4, -2.4];

/** Lay the surveyed routes, then infer one for each house without one. */
export function layRoutes(
  lots: Lot[],
  lanes: Strip[],
  wells: Well[],
  patch: ReturnType<typeof outdoors>["patch"],
  report: Report,
) {
  const reserved: Reserved[] = [];
  const gates: Gate[] = [];
  function reserve(strip: Strip, lot?: string) {
    reserved.push({ ...strip, lot, box: bounds(strip.shape) });
  }

  function connect(
    { lot, occupants }: Lot,
    route: Route,
    { strips, face }: Fit,
    found: Gate[],
  ) {
    const site = occupants.find((s) => s.id === route.structure);
    const door = route.path[0];
    if (!site || !door) return;
    site.courtDoor = door;
    if (!site.courtFaces?.includes(face)) {
      site.courtFaces ??= [];
      site.courtFaces.push({ ...face, doorOnly: true });
      const allowed = site.projections?.some(
        (p) =>
          p.edge === face.edge &&
          p.start <= face.start + 1e-6 &&
          p.end >= face.end - 1e-6,
      );
      if (!allowed) {
        site.projections ??= [];
        site.projections.push({
          ...face,
          distance: [1.5, 1.5],
          above: site.floor,
        });
      }
    }
    for (const strip of strips) {
      reserve(strip, lot.id);
      patch("earth", strip.shape, 0.004);
    }
    if (route.path.length > 1) lot.access ??= route.path;
    lot.routes ??= [];
    lot.routes.push(route);
    gates.push(...found);
  }

  // A surveyed route is part of the town's data. Refuse one that doesn't
  // fit instead of drawing something else.
  function survey(plan: Lot) {
    const { lot, ring, nearby } = plan;
    const fences = [...plan.surveyed, ...plan.fences.map((f) => f.line)];
    for (const r of plan.survey.routes ?? []) {
      const refuse = (reason: string) =>
        Error(`${lot.id}/${r.structure}: ${reason}`);
      const path = r.path.map(metres);
      if (path.length < 2) throw refuse("Invalid court door");
      const end = at(path, -1);
      const found: Gate[] = [];
      if (r.gate) {
        const j = ring.findIndex((a, i) => on(a, at(ring, i + 1), end));
        if (j < 0) throw refuse("Gate outside parcel");
        const gate = fitGate(
          [at(ring, j), at(ring, j + 1)],
          end,
          unit(sub(end, at(path, -2))),
        );
        if (typeof gate === "string") throw refuse(gate);
        if (!fences.some(([a, b]) => on(a, b, end)))
          throw refuse("Gate has no fence");
        found.push(gate);
      }
      const route = { ...r, path, gate: r.gate ? end : undefined };
      const own = plan.occupants.some((s) => s.id === r.structure);
      const fit = own
        ? fitRoute(ring, nearby, route, wells)
        : "Invalid court door";
      if (typeof fit === "string") throw refuse(fit);
      if (plan.surveyed.some((f) => openings(f, fit.strips).tight.length))
        throw refuse("Path too close to fence");
      connect(plan, route, fit, found);
    }
  }

  // An inferred route takes the first candidate that fits. It can never
  // refuse the town. The result is the reason if nothing fits.
  function attempt(plan: Lot, candidates: Candidate[]) {
    const fences = [...plan.surveyed, ...plan.fences.map((f) => f.line)];
    let reason: string | undefined;
    for (const { route, gates: found } of candidates) {
      const fit = fitRoute(
        plan.ring,
        plan.nearby,
        route,
        wells,
        plan.lane?.strip.shape,
      );
      if (typeof fit === "string") {
        reason ??= fit;
        continue;
      }
      const closed = fences.filter(
        ([a, b]) => !found.some((g) => on(a, b, g.at)),
      );
      if (fit.strips.some((s) => hits(s, closed))) {
        reason ??= "Path crosses fence";
        continue;
      }
      connect(plan, route, fit, found);
      const site = plan.occupants.find((s) => s.id === route.structure);
      if (site) site.courtDoorOptional = true;
      return;
    }
    return reason ?? "No well behind the door";
  }

  function infer(plan: Lot, { site, faces, out, box, slack }: Home) {
    const { ring, lane, well, open, nearby } = plan;
    /** Where a path straight out from a door joins the lane. */
    const join = (door: Point): Point => {
      if (!lane || !slack) return box.point(box.u(door), lane?.v ?? 0);
      // Rounding can put the lot a little out of line with its row.
      const [a, b] = lane.strip.line;
      const axis = sub(b, a);
      return move(door, out, cross(sub(a, door), axis) / cross(out, axis));
    };
    const doors = faces.flatMap((face) => {
      const half = snap((face.end - face.start) / 2);
      const axis = unit(edge(site.ring, face.edge));
      return shifts
        .filter((d) => !d || Math.abs(d) <= half - 1)
        .map((d) =>
          move(at(site.ring, face.edge), axis, face.start + half + d),
        );
    });
    const own = doors.flatMap((d) => wellRoutes(ring, site.id, d, out, wells));
    let reason: string | undefined;
    if (lane?.end && well) {
      reason = attempt(plan, laneRoutes(site.id, doors, join, lane.end, well));
      if (!reason) return;
    }
    const failed = attempt(plan, own);
    if (!failed) return;
    plan.reason = reason ?? plan.reason ?? failed;
    if (
      lane &&
      !attempt(
        plan,
        doors.map((d) => ({
          route: {
            structure: site.id,
            path: [d, join(d)],
          },
          gates: [],
        })),
      )
    )
      return;
    const fences: Segment[] = [
      ...plan.surveyed,
      ...plan.fences.map((f) => f.line),
    ];
    attempt(
      plan,
      straightRoutes(ring, site, nearby, wells, fences, doors, out, !open),
    );
  }

  for (const strip of lanes) reserve(strip);
  for (const plan of lots) {
    const { lot, occupants } = plan;
    for (const strip of streetDoors(occupants)) reserve(strip, lot.id);
    const garden = gardenPath(plan);
    if (garden) {
      reserve(garden, lot.id);
      patch("earth", garden.shape, 0);
    }
    survey(plan);
  }
  for (const plan of lots) {
    const { lot, homes, well } = plan;
    for (const home of homes)
      if (!lot.routes?.some((r) => r.structure === home.site.id))
        infer(plan, home);
    if (well && !lot.routes?.some((r) => r.well))
      report(
        lot.id,
        `No path to ${well.id}: ${plan.reason ?? "Surveyed routes end elsewhere"}`,
      );
  }
  return { reserved, gates };
}
