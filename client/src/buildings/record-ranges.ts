/**
 * What `record.ts` records of the ranges and their roofs. A list stands for the fields of a Rust
 * type, in their order.
 */
import { isDeepStrictEqual } from "node:util";
import { orient } from "./footprint";
import { at, draw, edge, move } from "./geometry";
import { breaks, planRanges, type Range, roofHeight } from "./ranges";
import {
  attempt,
  AWKWARD,
  divided,
  frame,
  lots,
  ranged,
  type Rings,
  roof,
  side,
  single,
  storey,
  SURROUNDINGS,
} from "./record-footprints";
import type { Point, Roof, Rule, Storey } from "./types";

/** `all` writes the walls of a storey even if they are the same as those of the storey below. */
export function range({ index, floors, roof, hall }: Range, all = false) {
  const walls = floors.map((f) => f.sides.map(side));
  return [
    index,
    floors.map((f, i) => [
      f.level,
      f.spec.surface,
      f.spec.height,
      f.base,
      f.height,
      f.ring,
      // Nothing for walls that are the same as those of the storey below
      !all && i && isDeepStrictEqual(walls[i], walls[i - 1]) ? null : walls[i],
    ]),
    [
      roof.spec.surface,
      roof.ring,
      frame(roof.box),
      roof.rise,
      roof.pitch,
      roof.eaves,
      roof.hips,
      roof.ridge,
      roof.faces,
      (roof.boards ?? []).map((b) => [b.a, b.b, b.drop, b.ends]),
      roof.planes,
    ],
    hall && [hall.count, hall.rows],
  ];
}

const jetty = (
  edge: "principal" | "street",
  mode: "along-sides" | "perpendicular",
  distance: number | Point,
): Storey => ({
  ...storey,
  surface: "oak",
  support: "frame",
  jetty: { edge, mode, distance },
});
const jettied = (...fields: Parameters<typeof jetty>): Rule => ({
  ...single,
  storeys: [{ ...storey, repeat: false }, jetty(...fields)],
  roof: { ...roof, family: "gable", pitch: [35, 55] },
});
const roofed = (fields: Partial<Roof>, rest: Partial<Rule> = {}): Rule => ({
  ...single,
  ...rest,
  roof: { ...roof, family: "gable", pitch: [20, 50], ...fields },
});
const bays: Rule["bays"] = { axis: "long", spacing: [3, 4], maximum: 3.5 };
const eaves = { overhang: 0.4, thickness: 0.1 };
const RULES: Rule[] = [
  single,
  roofed({}),
  roofed({ ridge: "front" }, { bays }),
  roofed({ ridge: "short", hipChance: 0.5, hipFraction: 0.3 }),
  roofed({ family: "hip", hipFraction: 0.5, maximumRise: 3 }),
  roofed({ family: "hip", hipFraction: 0.9 }),
  roofed({ family: "hip" }),
  roofed({ maximumRise: 0.5 }),
  roofed({ family: "lean-to", pitch: [5, 30] }),
  roofed({ family: "lean-to", ridge: "front", pitch: 12 }),
  roofed({ family: "inward", opening: [0.3, 0.4], pitch: [10, 30] }),
  roofed({ family: "inward", pitch: 15 }),
  roofed({ ...eaves, edge: { surface: "oak", at: "gable", drop: 0.06 } }),
  roofed({ ...eaves, edge: { surface: "oak", at: "eave", drop: 0.2 } }),
  roofed({
    ...eaves,
    family: "hip",
    hipFraction: 0.2,
    edge: { surface: "oak", drop: 0.1 },
  }),
  roofed({ ...eaves, overhang: 3, edge: { surface: "oak" } }),
  roofed({ ...eaves, ridge: "front", edge: { surface: "oak", drop: 0.1 } }),
  roofed({
    overhang: 0.4,
    ridge: "front",
    thickness: 0.5,
    edge: { surface: "oak", drop: 3 },
  }),
  roofed({ family: "flat", pitch: [10, 20] }),
  jettied("principal", "along-sides", 0.5),
  jettied("principal", "perpendicular", [0.2, 0.9]),
  jettied("street", "along-sides", [0.3, 0.6]),
  jettied("street", "perpendicular", 0.4),
  {
    ...single,
    storeys: [
      { ...storey, repeat: false },
      jetty("principal", "along-sides", 0.6),
      jetty("principal", "perpendicular", 0.5),
    ],
  },
  { ...ranged, ranges: { rearStoreys: 3 } },
  { ...ranged, bays: { ...bays, aisle: 0.25 } },
  {
    ...roofed({ ridge: "front" }),
    layout: "ranges",
    ranges: {
      rearStoreys: 1,
      rearHeight: 2.2,
      rearRoof: { ...roof, family: "lean-to", ridge: "front", pitch: 15 },
    },
  },
  ...[{}, { front: [-3, -1] }, { front: [0, 0] }, { front: [99, 99] }].map(
    (front): Rule => ({
      ...divided({ minimumRear: -1000, ...front }),
      roof: { ...roof, family: "hip", hipFraction: 0.3, pitch: [10, 40] },
    }),
  ),
  { ...divided({ front: [-3, -1] }), roof: { ...roof, overhang: 0.5 } },
  { ...single, layout: "hall", bays },
  { ...jettied("principal", "perpendicular", 0.5), roof },
  { ...single, storeys: [] },
];

/**
 * The ranges that plans put on lots. `plans` are those of packages, in place of the ones made here
 * and with `examples` added.
 */
export function ranges(rings: Rings, examples: Rule[], packaged?: Rule[]) {
  const names = ["house", "splayed", "stepped", "court", "divided"].concat(
    ["skewed", "bend", "clockwise", "pentagon", "city"],
    ["star-1", "star-3", "star-17", "hook"],
  );
  const known = { ...rings, ...AWKWARD };
  const chosen = names.map((name): [string, Point[]] => [
    name,
    known[name] ?? [],
  ]);
  const sites = lots(
    Object.fromEntries(chosen),
    (i) => SURROUNDINGS[i % SURROUNDINGS.length] !== "blocked",
  ).filter((lot) => attempt(() => orient(lot)).result);
  // A jetty that is high enough for the street until the storey below is lowered to fit the site
  const { house = [] } = rings;
  for (const lot of lots({ house }, (i) => SURROUNDINGS[i] === "street"))
    sites.push({
      ...lot,
      id: "house-lowered",
      seed: 1,
      projections: lot.projections?.map((p) => ({ ...p, above: 3 })),
    });
  const rules = packaged ?? [...RULES, ...examples];
  const cases = rules.flatMap((rule, i) =>
    sites.flatMap((lot, j) => {
      // More of the plans whose results depend on several things round a lot
      const { edge: board, family, opening } = rule.roof;
      const varied = board || opening || rule.storeys.length > 2;
      const every = packaged ? 2 : varied || lot.id.startsWith("hook") ? 9 : 23;
      // The ridge of this roof is outside the footprint.
      const outside =
        lot.id === "hook-open" && family === "hip" && rule.roof.maximumRise;
      const lowered =
        lot.id === "house-lowered" &&
        family === "flat" &&
        rule.storeys[1]?.jetty;
      if ((i + j) % every && !outside && !lowered) return [];
      const f = orient(lot);
      const storeys =
        Math.max(1, rule.storeys.length) + (draw(j, "more", i) < 0.4 ? 1 : 0);
      // About as high as the plan usually is, so that most of them fit
      const usual = attempt(
        () => at(planRanges(f, rule, storeys, true), 0).roof,
      );
      const { eaves, rise } = usual.result ?? { eaves: 7, rise: 1 };
      const share = at(
        [1, 1, 1.05, 0.93, 0.6, 1.8],
        Math.floor(6 * draw(i, "height", j)),
      );
      const height = lowered
        ? 5.2
        : Math.max(share * (eaves + rise - lot.floor), 2) || 5;
      const site = { ...lot, height };
      return [false, true].flatMap((nominal) => {
        if (nominal && j % 4) return [];
        const planned = attempt(() =>
          planRanges({ ...f, site }, rule, storeys, nominal),
        );
        const result = planned.result?.map((r) => range(r));
        const above = planned.result?.map(({ floors, roof }) => ({
          heights: roof.ring.map((p, k) =>
            roofHeight(roof, move(p, edge(roof.ring, k), 0.3)),
          ),
          breaks: at(floors, -1).sides.map((s) => breaks(roof, s)),
        }));
        return {
          lot: j,
          height,
          rule: i,
          storeys,
          nominal,
          ...planned,
          result,
          above,
        };
      });
    }),
  );
  return {
    rules: rules.map(({ layout, ranges, storeys, bays, roof }) => ({
      layout,
      ranges,
      storeys,
      bays,
      roof,
    })),
    lots: sites,
    cases,
  };
}
