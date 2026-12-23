import { expect, test } from "bun:test";
import {
  checkBands,
  checkFinishes,
  unknownFinishes,
  type Catalogue,
  type Factors,
  type Rule,
} from "tenure-client/buildings";
import { chooseFinish, rarity } from "./finishes";
import { word } from "./geometry";

type Choices = NonNullable<Rule["finishes"]>;
const rule: Rule = {
  layout: "single",
  storeys: [{ support: "wall", surface: "frame", height: 3 }],
  roof: { family: "flat", surface: "tile" },
};
function choose(
  finishes: Choices,
  seed: number,
  wall = "timber",
  factors?: Factors,
  wealthBand?: string,
) {
  const names = finishes.map((f) => [f.finish, {}]);
  const library = { finishes: Object.fromEntries(names) };
  const site = {
    seed,
    wall,
    wealthBand,
    roof: "tile",
  } as Parameters<typeof chooseFinish>[1];
  const plan = { ...rule, finishes };
  return chooseFinish({ library } as Catalogue, site, plan, factors);
}
const colours: Choices = [
  { finish: "cream-brown", weight: 43 },
  { finish: "cream-black", weight: 32 },
  { finish: "ochre-black", weight: 17 },
  { finish: "pink-black", weight: 8 },
  { finish: "red-brown" },
];
const seeds = Array.from({ length: 8000 }, (_, i) => i * 7919);

test("scores are whole numbers that any implementation can reproduce", () => {
  const seed = word(517742415, "finish.oak");
  expect(seed).toBe(741889083);
  expect(rarity(seed)).toBe(10880748720n);
  expect(rarity(0)).toBe(32n << 32n);
  expect(rarity(2 ** 32 - 1)).toBe(0n);
  expect(rarity(2 ** 31 - 1)).toBe(1n << 32n);
});
test("each finish takes its share in any order", () => {
  const total = colours.reduce((n, f) => n + (f.weight ?? 1), 0);
  const chosen = seeds.map((seed) => choose(colours, seed));
  for (const { finish, weight = 1 } of colours) {
    const share = chosen.filter((name) => name === finish).length;
    expect(Math.abs(share / seeds.length - weight / total)).toBeLessThan(0.015);
  }
  const reversed = colours.toReversed();
  expect(seeds.map((seed) => choose(reversed, seed))).toEqual(chosen);
});
test("adding, removing or reweighting a finish moves only the structures it gains or loses", () => {
  const green = { finish: "green-brown", weight: 25 };
  const heavier = { ...green, weight: 60 };
  const moved = { added: 0, grown: 0 };
  for (const seed of seeds) {
    const before = choose(colours, seed),
      after = choose([green, ...colours], seed),
      grown = choose([heavier, ...colours], seed);
    if (after !== before) {
      expect(after).toBe("green-brown");
      moved.added++;
    }
    if (grown !== after) {
      expect(grown).toBe("green-brown");
      moved.grown++;
    }
  }
  expect(moved.added / seeds.length).toBeCloseTo(25 / 126, 1);
  expect(moved.grown).toBeGreaterThan(0);
});
test("a rule accepts only constructions that its finishes suit", () => {
  const hall = { ...rule, finishes: [{ finish: "limed", wall: ["stone"] }] };
  const check = (when?: Rule["when"]) =>
    checkFinishes({
      parts: {},
      materials: {
        wall: { stone: "ashlar", timber: "frame" },
        roof: { tile: "tile" },
        surfaces: {},
      },
      library: { finishes: { limed: {} } },
      buildings: { "town-hall": [{ ...hall, when }] },
    } as unknown as Catalogue);
  expect(check()).toEqual([
    "No finish for timber and tile at /town-hall/0/finishes: add one, or limit the rule's `when`",
  ]);
  expect(check({ wall: ["stone"] })).toEqual([]);
});
test("a finish can be limited to constructions", () => {
  const finishes = [
    { finish: "limed", weight: 1000, wall: ["brick"] },
    { finish: "bare", wall: ["timber"], roof: ["tile"] },
  ];
  for (const seed of seeds.slice(0, 50)) {
    expect(choose(finishes, seed)).toBe("bare");
    expect(choose(finishes, seed, "brick")).toBe("limed");
  }
  expect(() => choose(finishes, 1, "stone")).toThrow("No finish suits");
});

/** Each finish's share of the seeds. */
function shares(finishes: Choices, factors?: Factors, band?: string) {
  const counts: Record<string, number> = {};
  for (const seed of seeds) {
    const name = choose(finishes, seed, "timber", factors, band) ?? "";
    counts[name] = (counts[name] ?? 0) + 1 / seeds.length;
  }
  return counts;
}
test("two towns with one tileset have mixes of their own", () => {
  const bright: Factors = {
    "ochre-black": 300,
    "pink-black": 400,
    "cream-brown": 50,
  };
  const plain: Factors = { "ochre-black": 0, "pink-black": 25, "red-brown": 0 };
  for (const factors of [bright, plain]) {
    const products = colours.map(
      ({ finish, weight = 1 }) => weight * (factors[finish] ?? 100),
    );
    const total = products.reduce((a, b) => a + b);
    const found = shares(colours, factors);
    for (const [i, { finish }] of colours.entries()) {
      const expected = (products[i] ?? 0) / total;
      expect(Math.abs((found[finish] ?? 0) - expected)).toBeLessThan(0.015);
      if (!expected) expect(found[finish]).toBeUndefined();
    }
  }
});
test("changing one factor moves structures only to or from that finish", () => {
  const town = { "cream-brown": 40, "pink-black": 150 };
  const none = Object.fromEntries(colours.map((f) => [f.finish, 0]));
  // The last case starts from a town that leaves out every finish.
  for (const [factors, low, high] of [
    [town, 0, 70],
    [town, 70, 1000],
    [none, 0, 5],
  ] as const) {
    let moved = 0;
    for (const seed of seeds) {
      const pick = (factor: number) =>
        choose(colours, seed, "timber", { ...factors, "ochre-black": factor });
      const before = pick(low),
        after = pick(high);
      if (before === after) continue;
      expect(after).toBe("ochre-black");
      moved++;
    }
    expect(moved).toBeGreaterThan(0);
  }
});
test("a town that leaves out every suitable finish keeps the plan's weights", () => {
  const finishes = [
    { finish: "limed", weight: 3, wall: ["timber"] },
    { finish: "bare", wall: ["timber"] },
    { finish: "brick", wall: ["brick"] },
  ];
  const factors = { limed: 0, bare: 0, brick: 500 };
  for (const seed of seeds.slice(0, 200))
    expect(choose(finishes, seed, "timber", factors)).toBe(
      choose(finishes, seed),
    );
});
test("wealth bands replace a finish's weight", () => {
  const finishes = [
    { finish: "bare", weight: 5 },
    { finish: "blue", weight: 5, weights: { poor: 1, rich: 15 } },
  ];
  for (const [band, share] of [
    ["poor", 1 / 6],
    ["rich", 3 / 4],
    ["constructor", 1 / 2],
    [undefined, 1 / 2],
  ] as const)
    expect(
      Math.abs((shares(finishes, undefined, band).blue ?? 0) - share),
    ).toBeLessThan(0.015);
});

test("faults in finishes are reported with their places", () => {
  const sprite = {
    surface: "frame",
    region: "stud",
    size: [1, 1],
    pivot: [0, 0],
  };
  const stud = {
    size: [1, 1, 0.1],
    stretch: ["x", "y"],
    clearance: [
      [0, 0, 0],
      [1, 1, 0.1],
    ],
    near: sprite,
    middle: sprite,
  };
  const baseColour = { width: 64, height: 64 };
  const regions = { stud: { origin: [0, 0], size: [8, 8] } };
  const catalogue = {
    parts: {
      stud,
      post: { ...stud, stretch: ["y", "x"] },
      sill: { ...stud, size: [2, 1, 0.1] },
    },
    materials: {
      wall: { timber: "frame", stone: "plain" },
      roof: { tile: "tile" },
      surfaces: {
        frame: { baseColour, regions },
        pink: { baseColour, regions },
        blank: { regions },
        plain: { baseColour },
        tile: {},
      },
    },
    library: {
      finishes: {
        pink: { surfaces: { frame: "pink" }, parts: { stud: "post" } },
      },
    },
    buildings: {
      house: [{ ...rule, finishes: [{ finish: "pink" }] }],
    },
  } as unknown as Catalogue;
  expect(checkFinishes(catalogue)).toEqual([]);
  expect(unknownFinishes(catalogue)).toEqual([]);
  expect(unknownFinishes(catalogue, { pink: 1000, constructor: 0 })).toEqual([
    "constructor",
  ]);
  const plan = {
    ...rule,
    finishes: [
      { finish: "pink", wall: ["timber"] },
      { finish: "blue", wall: ["timber"] },
      { finish: "pink", wall: ["timber"] },
    ],
  };
  catalogue.buildings = { barn: [{ grades: [{ weight: 1, plan }] }] };
  catalogue.library = {
    finishes: {
      pink: {
        surfaces: { frame: "plain", tile: "slate" },
        parts: { stud: "sill", post: "constructor" },
      },
      red: { surfaces: { frame: "blank", tile: "blank" } },
    },
  };
  expect(checkFinishes(catalogue)).toEqual([
    'Unknown finish "blue" at /barn/0/grades/0/plan/finishes/1',
    'Repeated finish "pink" at /barn/0/grades/0/plan/finishes/2',
    "No finish for stone and tile at /barn/0/grades/0/plan/finishes: add one, or limit the rule's `when`",
    '"sill" differs in size, stretch or clearance at /finishes/pink/parts/stud',
    'Unknown part "constructor" at /finishes/pink/parts/post',
    '"plain" has no region "stud" at /finishes/pink/surfaces/frame',
    'Unknown surface "slate" at /finishes/pink/surfaces/tile',
    '"blank" has no base colour image for regions at /finishes/red/surfaces/frame',
  ]);
});

test("a weight for a band that the ruleset lacks is reported with its place", () => {
  const weighted = (...bands: string[]) => ({
    ...rule,
    finishes: [
      { finish: "pink" },
      { finish: "blue", weights: Object.fromEntries(bands.map((b) => [b, 2])) },
    ],
  });
  const buildings = {
    house: [weighted("rich", "wealthy")],
    barn: [
      {
        grades: [{ weight: 1, plan: weighted("poor", "constructor") }],
        weights: { rich: [1], grand: [2] },
      },
    ],
  } as Catalogue["buildings"];
  expect(checkBands({ buildings }, ["poor", "rich"])).toEqual([
    'Unknown band "grand" at /barn/0/weights',
    'Unknown band "wealthy" at /house/0/finishes/1/weights',
    'Unknown band "constructor" at /barn/0/grades/0/plan/finishes/1/weights',
  ]);
});

test("weights for a band that are not one for each grade are reported", () => {
  const grades = [1, 1].map((weight) => ({ weight, plan: rule }));
  const buildings = {
    house: [
      { grades, weights: { poor: [2], middling: [2, 1], rich: [1, 2, 3] } },
    ],
  } as Catalogue["buildings"];
  expect(checkBands({ buildings }, ["poor", "middling", "rich"])).toEqual([
    "Expected 2 weights, found 1, at /house/0/weights/poor",
    "Expected 2 weights, found 3, at /house/0/weights/rich",
  ]);
});
