import {
  bounds,
  fits,
  footprint,
  meet,
  panel,
  walk,
  type Segment,
  type Well,
} from "./access";
import type { Point, Vector } from "./buildings";
import {
  at,
  centre,
  edge,
  left,
  length,
  move,
  overlap,
  rectangle,
  snap,
  sub,
  unit,
} from "./buildings/geometry";
import { layFences } from "./fences";
import {
  backLane,
  classify,
  layLanes,
  plotOf,
  wellAxis,
  type Home,
  type Lot,
  type Parcel,
} from "./lots";
import type { Fixture } from "./project";
import { outdoors, corridor } from "./outdoors";
import { layRoutes, type Report } from "./routes";
import type { Town, Package, Work } from "./town";

type Positioned = Extract<Work, { position: Vector }>;

const crops = ["vegetables", "beans", "herbs"];
const uses = new Set(["lane", "court", "green", "farmyard", "garden", "field"]);
// Outdoor objects that would block a path. Others are part of the ground,
// overhead, or structures of their own.
const barriers = new Set([
  "fence",
  "hurdle",
  "end-post",
  "hedge",
  "low-wall",
  "beans",
  "herbs",
  "vegetables",
  "sapling",
  "fruit-tree",
  "willow",
  "scrub",
  "reeds",
  "ditch",
  "woodshed",
  "workshop",
  "laundry",
  "water-tub",
  "chopping-block",
  "hen",
  "privy",
  "hay-cart",
  "trough",
  "horse",
  "bench",
  "cart",
  "cask",
  "compost",
  "dung",
  "haystack",
  "hitching-rail",
  "millstone",
  "pig",
  "pigsty",
  "stable",
  "stack",
  "woodpile",
]);
const isBarrier = (part: string) =>
  barriers.has(part) || part.startsWith("field-");
const metres = ([x, y]: Point): Point => [x / 10, y / 10];

/**
 * Lay out the outdoor space of every lot. Each step covers the whole town
 * and reads only what the steps before it decided.
 */
export function dressTown(
  town: Town,
  layers: Fixture["layers"],
  walkStairs = false,
  parts?: Package["parts"],
  report: Report = () => {},
  held?: Map<string, boolean[]>,
) {
  const parcels = layers.parcels.map((lot): Parcel => ({
    id: lot.id,
    ring: lot.ring.map(metres),
    structures: layers.structures
      .filter((s) => s.parcel === lot.id)
      .map((s) => s.id),
    use: lot.use ?? "",
    establishments:
      layers.establishments
        ?.filter((e) => e.parcel === lot.id)
        .map((e) => e.id) ?? [],
  }));
  town.parcels = parcels;
  const wells: Well[] = [];
  const unaligned = new Set(layers.water.map((w) => w.id));
  town.works = town.works.map((w) => {
    if (w.kind !== "well" || !("position" in w)) return w;
    const point: Point = [w.position[0], w.position[1]];
    const axis = unaligned.has(w.id) ? wellAxis(point, parcels) : w.axis;
    wells.push({ id: w.id, point, axis });
    return { ...w, axis };
  });
  const surveys = layers.parcels.flatMap((lot) =>
    (lot.fences ?? [])
      .map(([a, b]): Segment => [metres(a), metres(b)])
      .filter(([a, b]) => length(sub(b, a)) > 1e-6),
  );

  // 1. Classify each lot as private or shared.
  const lots = parcels.map((lot, i) =>
    classify(lot, at(layers.parcels, i), town.sites, wells, surveys, held),
  );
  // 2. Give the yards around each shared well a lane on one line.
  const lanes = layLanes(lots, town.sites, wells, surveys);
  // 3. Lay the routes, surveyed ones first.
  const works: Town["works"] = [];
  // Patches of ground leave ponds open, and nothing is planted in them.
  const ponds = town.works.flatMap((w) =>
    "ring" in w && w.kind === "water" && !w.banks ? [w.ring] : [],
  );
  const { place, patch } = outdoors(works, town.works.length, ponds);
  const { reserved, gates } = layRoutes(lots, lanes, wells, patch, report);
  // 4. Lay the fences, open where a path crosses them.
  layFences(lots, town.sites, wells, reserved, gates, place, report);
  // 5. Place a gate wherever a route has one in a fence.
  const placed: Point[] = [];
  for (const { at: p, axis } of gates) {
    if (placed.some((q) => length(sub(p, q)) < 1e-3)) continue;
    placed.push(p);
    place("gate-foot", p, [-axis[0], -axis[1]]);
  }
  // 6. Place planting and outdoor objects clear of the paths, and of
  // everything placed before them.
  const solid: { shape: Point[]; box: ReturnType<typeof bounds> }[] = [];
  const add = (shape: Point[]) => solid.push({ shape, box: bounds(shape) });
  for (const w of works)
    if ("position" in w && w.part && isBarrier(w.part)) add(outlineOf(w));
  const fences = solid.slice();
  town.works = town.works.filter((w) => {
    if (!("position" in w) || !w.part || !isBarrier(w.part)) return true;
    const shape = outlineOf(w);
    if (!blocks(shape)) {
      add(shape);
      return true;
    }
    report(w.id, "Left out because it blocks a path");
    return false;
  });
  for (const plan of lots) placeSurveyed(plan);
  for (const plan of lots) furnish(plan);
  for (const well of wells) placeApron(well);
  if (walkStairs) placeStairs();
  town.works.push(...works);

  function outlineOf(w: Positioned) {
    const [x, y] = w.position;
    return footprint(parts, w.part ?? "", [x, y], w.axis, w.scale);
  }

  function blocks(shape: Point[]) {
    const box = bounds(shape);
    return reserved.some((r) => meet(r.box, box) && overlap(r.shape, shape));
  }

  // Leave out a surveyed object only if it blocks a path.
  function placeSurveyed({ lot, ring, survey }: Lot) {
    const x = unit(edge(ring, 0));
    for (const { kind, at: point } of survey.points ?? []) {
      const p = metres(point);
      if (isBarrier(kind)) {
        const shape = footprint(parts, kind, p, x),
          box = bounds(shape);
        const name = `${kind} at ${point.join(", ")}`;
        if (blocks(shape)) {
          report(lot.id, `${name} left out: blocks a path`);
          continue;
        }
        if (fences.some((f) => meet(f.box, box) && overlap(f.shape, shape)))
          report(lot.id, `${name} overlaps a fence`);
        add(shape);
      }
      place(kind, p, x);
    }
  }

  function furnish(plan: Lot) {
    const { lot, survey, ring, occupants, homes, open, regular } = plan;
    const extent = bounds(ring);
    const near = (r: { box: typeof extent }) => meet(r.box, extent);
    const blocked = [
      ...occupants.map((s) => s.ring),
      ...ponds,
      ...wells.map((w) => footprint(parts, "well", w.point, w.axis)),
      ...reserved.filter(near).map((r) => r.shape),
      ...solid.filter(near).map((r) => r.shape),
    ];
    function plant(part: string, p: Point, axis: Point, scale?: Vector) {
      const shape = footprint(parts, part, p, axis, scale);
      if (!fits(shape, ring, blocked)) return;
      blocked.push(shape);
      add(shape);
      place(part, p, axis, scale);
    }
    const [home] = homes;
    if (home && regular) {
      const { point, along } = home.box;
      // Earth on the back lane, as far as the far side of a shared one.
      const depth = open
        ? Math.max(3, (plan.lane?.v ?? 0) + walk / 2)
        : survey.fences?.length
          ? 0
          : backLane;
      if (depth) {
        const lane = corridor(
          point(0, depth / 2),
          point(along, depth / 2),
          depth,
        );
        patch("earth", lane, -0.006);
        if (!open) blocked.push(lane);
      }
    }
    if (home && !open) furnishYard(home, regular, plant);
    if (uses.has(lot.use)) furnishLand(plan, plant);
  }

  type Plant = (part: string, p: Point, axis: Point, scale?: Vector) => void;
  function furnishYard(home: Home, regular: boolean, plant: Plant) {
    const { site, box, width, depth, slack } = home;
    const wide = width + slack,
      deep = depth + slack;
    const { point, x: axis } = box;
    if (!regular) {
      if (deep > 4) plant(at(crops, site.seed), point(1.32, depth - 2.5), axis);
      return;
    }
    if (wide < 5.7 || deep < 6) return;
    plant(at(crops, site.seed), point(1.32, depth - 2.5), axis);
    const item = site.seed % 7;
    const smith = site.establishments?.some((e) => e.kind === "smithy");
    if ((smith || item === 4) && wide >= 6.25 && deep >= 6.4) {
      // Turn the open side towards the central path.
      plant(
        smith ? "workshop" : "woodshed",
        point(width - 1.38, depth - 2.35),
        [axis[1], -axis[0]],
      );
    } else if (item === 5)
      plant("laundry", point(width - 1.4, depth - 2.1), left(axis));
    else if (item !== 0)
      plant(
        item === 1 ? "water-tub" : item === 2 ? "chopping-block" : "hen",
        point(width - 1.2, depth - 1.65),
        axis,
      );
    if (deep < 15) return;
    plant("sapling", point(width - 1.3, depth - 5), axis);
    plant(at(crops, site.seed + 1), point(1.32, depth - 6), axis);
    // The canopy fills the space between the side fence and the path.
    const middle = box.u(home.door);
    const canopy = Math.min(0.68, (middle - walk / 2 - panel - 0.04) / 3.7);
    const u = panel + 0.02 + 1.85 * canopy;
    plant("fruit-tree", point(u, depth - 10), axis, [canopy, 0.8, canopy]);
    plant("privy", point(1, 2.1), [-axis[0], -axis[1]]);
  }

  function furnishLand({ lot, ring }: Lot, plant: Plant) {
    const grass =
      lot.use === "green" || lot.use === "garden" || lot.use === "field";
    patch(
      grass ? "ground" : lot.use === "court" ? "paving" : "earth",
      lot.ring,
      -0.01,
    );
    const plot = plotOf(ring, unit(edge(ring, 0)));
    if (!plot) return;
    const { point, along, across, x } = plot;
    const w = snap(along),
      d = snap(across);
    if (lot.use === "garden") {
      for (let i = 2; i < w - 1; i += 3) {
        if (Math.abs(i - w / 2) < 1.8) continue;
        for (let j = 3; j < d * 0.55 - 1.5; j += 3.6)
          plant(at(crops, Math.round(i + j)), point(i, j), x);
      }
      for (let i = 3; i < w - 2; i += 5)
        for (let j = d * 0.55 + 3; j < d - 2; j += 5)
          if (Math.abs(i - w / 2) > 2) plant("fruit-tree", point(i, j), x);
    }
    if (lot.use === "field") {
      // Keep inside the sides of a lot that is a little out of square.
      const fill = rectangle(ring) ? 1 : 0.97;
      plant("field-winter", centre(lot.ring), x, [
        (fill * w) / 12,
        1,
        (fill * d) / 36,
      ]);
    }
    if (lot.use === "farmyard" && d >= 14 && w >= 4) {
      plant("hay-cart", point(w / 2, 5), x);
      plant("trough", point(w / 2, d - 2), x);
      plant("horse", point(w / 2, d - 5), x);
    }
    if (lot.use === "green" && w >= 3)
      for (let j = 3; j < d - 2; j += 7) plant("sapling", point(w / 2, j), x);
  }

  // Only the stone bench on the apron stands above walking level. The well
  // itself has paving even if there is no room for the bench.
  function placeApron({ point, axis: x }: Well) {
    const around = wells
      .filter((w) => w.point !== point)
      .map((w) => footprint(parts, "well", w.point, w.axis));
    const axes: Point[] = [x, left(x), [-x[0], -x[1]], [x[1], -x[0]]];
    const benchAt = (axis: Point) => {
      const middle = move(point, left(axis), -1.67);
      return corridor(
        move(middle, axis, -0.615),
        move(middle, axis, 0.615),
        0.47,
      );
    };
    const axis = axes.find((axis) => {
      const bench = benchAt(axis);
      const box = bounds(bench);
      return (
        !blocks(bench) &&
        !around.some((w) => overlap(bench, w)) &&
        !town.sites.some((s) => overlap(bench, s.ring)) &&
        !solid.some((s) => meet(s.box, box) && overlap(bench, s.shape))
      );
    });
    if (!axis) return;
    add(benchAt(axis));
    place("well-apron", point, axis, undefined, 0.014);
  }

  function placeStairs() {
    for (const w of town.works) {
      if (w.kind !== "town-wall" || !("position" in w) || (w.length ?? 0) < 35)
        continue;
      const [x, y] = w.position;
      const start = move(move([x, y], w.axis, 13), left(w.axis), 1.8);
      place("walk-stair", start, w.axis);
    }
  }
}
