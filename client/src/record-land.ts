/** What dresses the land of a town returns, for `record-prepare.ts`. */
import { readFileSync } from "node:fs";
import { align } from "./align";
import type { Part, Point } from "./buildings";
import { at, move, sub } from "./buildings/geometry";
import { digest } from "./buildings/record-json";
import { dressTown } from "./land";
import { project, type Fixture } from "./project";
import { between, chance, count, pick, turned, turns } from "./record-chance";
import { doors, listed, village } from "./record-layouts";
import type { Town, Work } from "./town";

/** Towns chosen for the mistakes they catch in the placement of objects and plants. */
const seeds = [
  0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 30, 49, 156, 305, 420, 425, 517, 549,
  559, 579, 581, 861, 962, 969, 1061, 1097, 1147, 1313, 1388, 1550, 1639, 1660,
  2025, 2064, 2506, 2648,
];
/** How many of the towns made here are recorded in full */
const FULL = 1;

const mesh = {
  path: "part.glb",
  triangles: 1,
  bindings: {},
  colourScale: 1,
  attributes: [],
};
/** Parts that take more or less space than the client allows for one that it doesn't know */
export const parts = Object.fromEntries(
  (
    [
      ["well", [-1.3, -1.5], [1.3, 1.5]],
      ["hen", [-0.2, -0.3], [0.2, 0.3]],
      ["sapling", [-0.6, -0.6], [0.6, 0.7]],
      ["fruit-tree", [-1.8, -1.9], [1.85, 1.8]],
      ["fence", [-1, -0.05], [1, 0.05]],
      ["beans", [-0.9, -2], [0.9, 2]],
      ["cart", [-1.2, -2.4], [1.2, 1.1]],
    ] as [string, Point, Point][]
  ).map(([name, [x0, y0], [x1, y1]]): [string, Part] => [
    name,
    {
      size: [x1 - x0, 1, y1 - y0],
      stretch: [],
      clearance: [
        [x0, 0, y0],
        [x1, 1, y1],
      ],
      near: mesh,
      middle: mesh,
    },
  ]),
);

/** A village whose lots have every kind of use, with surveyed objects and other works */
function furnished(seed: number): Fixture {
  const fixture = village(seed, undefined, "deep");
  const { layers } = fixture;
  const uses = ["lane", "court", "green", "farmyard", "garden", "field"];
  const empty = new Set<string>();
  for (const [i, lot] of layers.parcels.entries()) {
    const use = pick(seed, "land", ["", "", ...uses], i);
    if (use) lot.use = use;
    if (use && pick(seed, "empty", [true, true, false], i)) {
      empty.add(lot.id);
      lot.routes = lot.fences = undefined;
      // Some are too small for what would grow there.
      const size = (purpose: string) =>
        pick(seed, purpose, [1, 1, 0.5, 0.3, 2.5], i);
      const corner = at(lot.ring, 0);
      const [x, y] = [
        sub(at(lot.ring, 1), corner),
        sub(at(lot.ring, -1), corner),
      ];
      const [far, deep] = [
        move(corner, x, size("width")),
        move([0, 0], y, size("depth")),
      ];
      const ring = [corner, far, move(far, deep, 1), move(corner, deep, 1)];
      // An outline can also be clockwise, or have a corner in the middle of a side.
      const shape = pick(seed, "outline", ["", "", "clockwise", "corner"], i);
      if (shape === "clockwise") ring.reverse();
      if (shape === "corner") ring.splice(1, 0, move(corner, x, 0.5));
      lot.ring = ring.map(([x, y]): Point => [Math.round(x), Math.round(y)]);
    }
    if (chance(seed, "speck", i) < 0.05)
      lot.fences?.push([at(lot.ring, 0), at(lot.ring, 0)]);
    const [a, b, d] = [at(lot.ring, 0), at(lot.ring, 1), at(lot.ring, -1)];
    const surveyed = pick(seed, "points", [0, 0, 1, 2, 4], i);
    if (surveyed)
      lot.points = count(surveyed).map((k) => {
        const place = (purpose: string) =>
          chance(seed, `${purpose} ${i}`, k) * 1.1 - 0.05;
        const [u, v] = [place("east"), place("north")];
        const [x, y] = [sub(b, a), sub(d, a)];
        const p: Point = [
          a[0] + x[0] * u + y[0] * v,
          a[1] + x[1] * u + y[1] * v,
        ];
        const kinds = ["trough", "sapling", "lamp", "field-hay", "bench"];
        return {
          kind: pick(seed, `kind ${i}`, kinds, k),
          at: pick(seed, `exact ${i}`, [false, true], k)
            ? p
            : [Math.round(p[0]), Math.round(p[1])],
        };
      });
  }
  layers.structures = layers.structures.filter((s) => !empty.has(s.parcel));
  layers.establishments = layers.structures.flatMap((s, i) => {
    const kind = pick(seed, "trade", ["", "", "smithy", "bakery"], i);
    const parcel = pick(seed, "on a lot", [s.parcel, undefined], i);
    return kind ? [{ id: `${s.id}-shop`, kind, structure: s.id, parcel }] : [];
  });
  return {
    ...fixture,
    works: [...given(seed), ...blocking(seed, layers)],
    walkStairs: seed % 3 !== 0,
  };
}

const everything =
  `fence hurdle end-post hedge low-wall beans herbs vegetables sapling fruit-tree willow scrub reeds ditch woodshed workshop laundry water-tub chopping-block hen privy hay-cart trough horse bench cart cask compost dung haystack hitching-rail millstone pig pigsty stable stack woodpile field-hay field lamp gate-foot well-apron tower`.split(
    " ",
  );

/** One of every kind of object, all on the first surveyed path */
function blocking(seed: number, { parcels }: Fixture["layers"]): Work[] {
  const path = parcels.find((lot) => lot.routes?.length)?.routes?.[0]?.path;
  if (!path || chance(seed, "blocking") > 0.15) return [];
  const [x, y] = move(at(path, 0), sub(at(path, 1), at(path, 0)), 0.5);
  return everything.map((part) => ({
    id: `${part}-on-path`,
    kind: "decoration",
    position: [x / 10, y / 10, 0],
    axis: [1, 0],
    part,
  }));
}

/** Works that a town can have before it is dressed, in the middle of a village */
function given(seed: number): Work[] {
  const place = (purpose: string): Point => [
    between(seed, `${purpose} x`, -5, 35),
    between(seed, `${purpose} y`, -5, 50),
  ];
  const axis = pick(seed, "works", turns);
  const object = (kind: string, part?: string, more = {}): Work => ({
    id: part ?? kind,
    kind,
    position: [...place(part ?? kind), 0],
    axis,
    part,
    ...more,
  });
  const pond = turned(axis, place("pond"));
  const all: Work[] = [
    object("decoration", "cart"),
    object("decoration", "hedge", { scale: [3, 1, 0.5] }),
    object("decoration", "woodpile"),
    object("decoration", "lamp"),
    object("decoration", ""),
    object("stall", undefined, { market: "fair", length: 40 }),
    object("town-wall", undefined, { length: 35, width: 2 }),
    object("town-wall", "low-wall", { length: 34.9 }),
    object("town-wall", "tower"),
    object("well"),
    // Only a well or a wall with a position counts.
    ...["well", "town-wall"].map((kind) => ({
      id: `${kind}-ground`,
      kind,
      ring: (
        [
          [0, 0],
          [1, 0],
          [1, 1],
        ] as Point[]
      ).map(pond),
      height: 0,
    })),
    {
      id: "pond",
      kind: "water",
      ring: (
        [
          [0, 0],
          [4, 0],
          [5, 3],
          [1, 4],
        ] as Point[]
      ).map(pond),
      height: -0.5,
    },
    {
      id: "river",
      kind: "water",
      ring: (
        [
          [0, 0],
          [9, 0],
          [9, 4],
          [0, 4],
        ] as Point[]
      ).map(turned(axis, place("river"))),
      height: -1,
      banks: true,
    },
  ];
  return all.filter((_, i) => chance(seed, "given", i) < 0.4);
}

/** What the Rust crate reads of a town before it is dressed, and what the town is like after that */
function dressed(
  fixture: Fixture,
  known: boolean,
  full: boolean,
  change?: (town: Town) => void,
) {
  const { layers, held } = align(fixture.layers);
  const { city, ruleset, sites, works, reservations } = project({
    ...fixture,
    undressed: true,
  });
  const covers = new Set(layers.parcels.map((lot) => `${lot.id}-ground`));
  const town: Town = {
    ...{ city, ruleset, sites, reservations },
    works: works.filter((w) => !covers.has(w.id)),
  };
  change?.(town);
  const before = structuredClone(town);
  const notices: [string, string][] = [];
  const stairs = !!fixture.walkStairs;
  const record = (value: unknown[]) => (full ? value : digest(value));
  let result:
    | { error: string }
    | Record<
        "works" | "doors" | "parcels" | "notices",
        ReturnType<typeof record>
      >;
  try {
    dressTown(
      town,
      layers,
      stairs,
      known ? parts : undefined,
      (owner, message) => notices.push([owner, message]),
      held,
    );
    result = {
      works: record(listed(town.works)),
      doors: record(doors(town.sites)),
      parcels: record(
        (town.parcels ?? []).map((lot) => [
          ...[lot.id, lot.ring, lot.use, lot.structures, lot.establishments],
          lot.access ?? [],
          lot.routes?.map((r) => [r.structure, r.path, r.gate, r.well]) ?? [],
        ]),
      ),
      notices: record(notices),
    };
  } catch (e) {
    result = { error: (e as Error).message };
  }
  return {
    layers: {
      parcels: layers.parcels.map(
        ({ id, ring, use, routes, fences, points }) => ({
          ...{ id, ring, use, routes, fences, points },
        }),
      ),
      structures: layers.structures.map(({ id, parcel, footprint }) => ({
        ...{ id, parcel, footprint },
      })),
      establishments: layers.establishments?.map(({ id, parcel }) => ({
        ...{ id, parcel },
      })),
      water: layers.water.map(({ id }) => ({ id })),
    },
    town: before,
    held: Object.fromEntries(held),
    stairs,
    known,
    ...result,
  };
}

/** Wells whose benches have little room, beyond the edge of the village. */
function benches(): Work[] {
  const well = (x: number, y = 100, axis: Point = [1, 0]): Work => ({
    id: `well-${x}-${y}`,
    kind: "well",
    position: [x, y, 0],
    axis,
  });
  const pile = (x: number, y: number): Work => ({
    id: `pile-${x}-${y}`,
    kind: "decoration",
    part: "woodpile",
    position: [x, y, 0],
    axis: [1, 0],
  });
  return [
    // The first bench is over three metres from its well. The second has to turn to avoid it.
    well(100, 100, [2, 0]),
    well(100, 94.99, [-1, 0]),
    // A pile just clears the side of one bench and the end of another.
    well(120),
    pile(120, 97.09),
    well(140),
    pile(138.34, 98.33),
    // The first bench would run into the second well.
    well(160),
    well(160, 98),
    // Only the fourth direction fits.
    well(180),
    pile(180, 98),
    pile(182, 100),
    pile(180, 102),
  ];
}

export function land(cities: string[]) {
  const towns = cities.length
    ? cities.map((path) =>
        dressed(JSON.parse(readFileSync(path, "utf8")), false, true),
      )
    : seeds.map((seed, i) =>
        dressed(
          furnished(seed),
          seed % 2 === 1,
          i < FULL,
          ({ sites, works }) => {
            // One more than this has more than 32 bits.
            for (const [i, site] of sites.entries())
              if (i % 5 === 0) site.seed = 0xffffffff;
            if (seed < 2) works.push(...benches());
          },
        ),
      );
  return { parts, towns };
}
