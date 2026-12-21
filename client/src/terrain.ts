import type { Vector } from "./buildings";
import type { Town } from "./town";

// Cross sections of the French preview in east, north and elevation.
// The crossing fixes the upstream level. The wheel takes a 60 cm fall.
const head = -5.95,
  tail = head - 0.6,
  floor = tail - 0.07,
  grade = -0.04;

export function riverside(town: Town) {
  const mill = town.sites.find((s) => s.id === "mill");
  if (!mill) return;
  mill.floor = floor;
  for (const span of mill.projections ?? []) {
    span.above += floor;
    if (span.ground !== undefined) span.ground += floor;
  }
  town.works = town.works.filter(
    (w) => !["river", "north-bank", "south-bank", "mill-lane"].includes(w.id),
  );
  const terrain: NonNullable<Town["terrain"]> = [];
  town.terrain = terrain;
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
      town.works.push({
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
}
