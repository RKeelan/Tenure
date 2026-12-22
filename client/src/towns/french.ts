import type { Point, Vector } from "../buildings";
import { at, length, sub, centre } from "../buildings/geometry";
import type { Fixture } from "../project";
import type { Town, Work } from "../town";
import { outdoors } from "../outdoors";
const views: NonNullable<Town["views"]> = {
  Town: [175, 0, 75, 105, 266, 360],
  Market: [199, 3, 90, -32, 35, 39],
  Church: [139, 6, 105, -47, 32, 37],
  Priory: [207, 5, 157, -62, 48, 48],
  Bridge: [172, -1, -48, -64, 23, 33],
  Gate: [172, 10, -12, -19, 14, 40],
  Street: [94, 4, 84, -23, 0.5, 0],
  "Main street": [172, 1.45, 27, 0, 0.2, 24],
  Shopfront: [70.6, 1.4, 45, -2.4, 0.25, 5.45],
  Yard: [73.2, 0.85, 57.1, -1.1, 0.8, -5.9],
  Block: [87, 1, 63, 8, 49, 16],
  Garden: [47, 1, 155, 14, 24, 24],
  Cemetery: [129, 2, 155, 25, 26, 25],
  "Corner tower": [367, 8, 244, -18, 13, 20],
  "Under the hall": [206, 1.45, 114, 0, 0.2, 24],
  Mill: [190, -4, -29, 16, 10, 17],
};
const trades: Record<string, string> = {
  "block-1-1-1-building": "drapery",
  "block-1-1-2-building": "bakery",
  "block-1-1-3-building": "tavern",
  "block-1-1-11-building": "smithy",
  "block-1-1-12-building": "shoemaker-shop",
};

// Cross sections of the French preview in east, north and elevation.
// The crossing fixes the upstream level. The wheel takes a 60 cm fall.
const head = -5.95,
  tail = head - 0.6,
  floor = tail - 0.07,
  grade = -0.04;

function riverside(works: Work[]) {
  const terrain: NonNullable<Town["terrain"]> = [];

  function strip(surface: string, a: Vector[], b: Vector[]) {
    terrain.push({ surface, a, b });
  }
  function slab(
    surface: string,
    x: number,
    u: number,
    y: number,
    v: number,
    h: number,
    k = h,
  ) {
    strip(
      surface,
      [
        [x, y, h],
        [x, v, h],
      ],
      [
        [u, y, k],
        [u, v, k],
      ],
    );
  }
  // Interpolate the two shores independently away from the bridge.
  const sections = [
    -1500, -800, -500, -300, -150, -70, -10, 52, 100, 145, 165, 175, 178.08,
    181, 188, 193, 201, 203.92, 215, 224, 236, 280, 320, 370, 460, 580, 720,
    940, 1500,
  ];
  function profile(x: number) {
    const level = x <= 188 ? head : tail;
    const bend = x < 145 || x > 236 ? 9 * Math.sin(x / 70) : 0;
    const south = -86 + bend,
      north = -38 + bend * 0.6;
    const bank = x >= 178.08 && x <= 224 ? floor - 0.04 : grade;
    const ramp =
      grade + (floor - grade) * Math.min(1, Math.max(0, (x - 175) / 40));
    const road = x >= 175 && x <= 224 ? ramp : grade;
    const column = (...rows: [number, number][]): Vector[] =>
      rows.map(([y, z]) => [x, y, z]);
    return {
      south: column(
        [-1500, grade],
        [-112, grade],
        [-90 + bend, grade],
        [south, level],
      ),
      water: Array.from({ length: 17 }, (_, i): Vector => [
        x,
        south + ((north - south) * i) / 16,
        level,
      ]),
      bank: column(
        [north, level],
        [-34 + bend * 0.6, bank],
        [-29.7, bank],
        [-21.7, bank],
        [-18.6, bank],
        [-18, road],
        [-14, road],
        [-13.3, grade],
        [1500, grade],
      ),
    };
  }
  let previous = profile(-1500);
  for (const x of sections.slice(1)) {
    const next = profile(x);
    strip("ground", previous.south, next.south);
    strip("water", previous.water, next.water);
    // Dress the cut behind the mill with masonry on the steep faces.
    if (x > 175 && x <= 224) {
      strip("ground", previous.bank.slice(0, 5), next.bank.slice(0, 5));
      strip("stone", previous.bank.slice(4, 6), next.bank.slice(4, 6));
      strip("ground", previous.bank.slice(5, 7), next.bank.slice(5, 7));
      strip("stone", previous.bank.slice(6, 8), next.bank.slice(6, 8));
      strip("ground", previous.bank.slice(7), next.bank.slice(7));
    } else strip("ground", previous.bank, next.bank);
    previous = next;
  }
  // The cart road doubles back below the retaining wall to reach the door.
  slab("street", 174.7, 175, -18, -14, 0.015);
  slab("street", 175, 215, -18, -14, 0.015, floor + 0.055);
  slab("earth", 215, 224, -28, -14, floor + 0.06);
  slab("earth", 183, 215, -21.7, -18.6, floor + 0.015);
  for (const [west, east, level] of [
    [181, 186, head],
    [194, 201, tail],
  ] as const) {
    const count = Math.ceil((east - west) / 2),
      bay = (east - west) / count;
    for (let i = 0; i < count; i++) {
      works.push({
        kind: "decoration",
        part: "channel",
        id: `race-${west}-${i}`,
        position: [west + (i + 0.5) * bay, -31.32, level],
        axis: [1, 0],
        scale: [bay / 2, 1, 1],
      });
    }
  }
  // The intake stands above the mill yard. Line all three exposed edges.
  for (const x of [178.08, 181]) {
    const y = x === 181 ? -32.78 : -29.86;
    strip(
      "stone",
      [
        [x, -38, head],
        [x, y, head],
      ],
      [
        [x, -38, floor - 0.04],
        [x, y, floor - 0.04],
      ],
    );
  }
  strip(
    "stone",
    [
      [178.08, -29.86, floor - 0.04],
      [178.08, -29.86, head],
    ],
    [
      [181, -29.86, floor - 0.04],
      [181, -29.86, head],
    ],
  );
  slab("water", 178.08, 181, -38, -29.86, head);
  slab("water", 201, 203.92, -38, -29.86, tail);
  return terrain;
}
export function frenchTown(source: Fixture): Fixture {
  const layers = structuredClone(source.layers);
  const works: Work[] = [];
  const { place, strip } = outdoors(works);
  const east: Point = [1, 0];
  const wells = layers.water.flatMap((w) =>
    w.kind === "well" ? [[w.at[0] / 10, w.at[1] / 10] as Point] : [],
  );
  if (!layers.establishments)
    layers.establishments = layers.structures.flatMap(({ id, parcel }) => {
      const kind = trades[id];
      return kind ? [{ id: `sample-${id}`, kind, structure: id, parcel }] : [];
    });
  for (const lot of layers.parcels) {
    if (
      ["lane", "court", "green", "farmyard", "garden", "field"].includes(lot.id)
    )
      lot.use ??= lot.id;
  }
  const burial = layers.parcels.find((p) => p.id === "burial-ground");
  if (burial) {
    burial.use = "cemetery";
    place(
      "cemetery-yard",
      centre(burial.ring.map(([x, y]) => [x / 10, y / 10])),
      [-1, 0],
      undefined,
      0.013,
    );
    strip([137, 158], [142, 158], 1.8, 0.005);
    strip([142, 158], [142, 151], 1.8, 0.005);
  }
  const lane = layers["street-segments"].find((r) => r.id === "mill-lane");
  if (lane) lane.surveyed = true;
  const mill = layers.structures.find((s) => s.id === "mill");
  if (mill) mill.floor = floor;
  place("abutment", [172, -34], [0, 1], undefined, 0.02);
  place("abutment", [172, -90], [0, -1], undefined, 0.02);
  place("bank-stair", [166, -38], [0, 1], [0.56, 5.8 / 4.5, 1], -5.8);
  strip([166, -33.5], [166, -20], 1.8, 0);
  strip([166, -20], [169.3, -20], 1.8, 0);
  for (const x of [28, 57, 90, 115, 145, 244, 263, 278, 303, 315, 355]) {
    place("willow", [x, -26], east, [1, 1 + (x % 5) * 0.06, 1]);
    const bend = x < 145 || x > 236 ? 9 * Math.sin(x / 70) : 0;
    place(
      "reeds",
      [x, -38.5 + bend * 0.6],
      east,
      undefined,
      x < 188 ? -5.95 : -6.55,
    );
  }
  for (const x of [-80, -34, 24, 65, 99, 137, 209, 255, 310, 350, 380, 415]) {
    for (const y of [289, -158]) {
      const kinds = ["pasture", "winter", "spring", "fallow", "tilled", "hay"];
      place(`field-${at(kinds, x + y)}`, [x, y], east, [2.15, 1, 1.86]);
    }
  }
  for (const x of [-62, 420])
    for (let i = 0; i < 10; i++) {
      const y = 12 + 23 * i;
      place(
        `field-${at(["winter", "spring", "hay", "pasture", "fallow"], i + x)}`,
        [x, y],
        [0, 1],
        [1.76, 1, 1.95],
      );
      if (i % 3 === 0)
        for (let j = 0; j < 4; j++) place("scrub", [x - 33 + j * 4, y + 11]);
    }
  for (const y of [-171, 318]) place("track", [172, y], [0, 1], [22, 1, 1]);
  const goods = ["grain", "bakery", "butchery", "drapery"];
  for (const x of [178, 182, 190, 194, 199.3, 212.7, 218, 222, 232, 236]) {
    const outside = x < 197 || x > 215;
    for (let i = 0; i < 7; i++) {
      const p: Point = [x, 89.3 + (i * 32) / 7];
      if (wells.some((w) => length(sub(w, p)) < 5)) continue;
      const facing: Point = x < 206 ? [0, 1] : [0, -1];
      const market = [178, 194, 218, 236].includes(x) ? "fair" : "weekly";
      place(
        `table-${at(goods, Math.floor(x) + i)}`,
        p,
        facing,
        undefined,
        0.013,
        market,
      );
      if (outside) place("awning", p, facing, undefined, 0.013, market);
    }
  }

  return {
    ...source,
    layers,
    views,
    works,
    terrain: riverside(works),
    walkStairs: true,
    markets: [
      { label: "Weekly market", groups: ["weekly"] },
      { label: "Ordinary day", groups: [] },
      { label: "Annual fair", groups: ["weekly", "fair"] },
    ],
  };
}
