/** What lays out the yards of a town returns, for `record-prepare.ts`. */
import { readFileSync } from "node:fs";
import { exit, type Segment, type Strip, type Well } from "./access";
import { align } from "./align";
import type { Point, Site } from "./buildings";
import { at, length, move, rectangle, sub, unit } from "./buildings/geometry";
import { digest } from "./buildings/record-json";
import { layFences } from "./fences";
import {
  classify,
  layLanes,
  plotOf,
  wellAxis,
  type Lot,
  type Parcel,
} from "./lots";
import { outdoors } from "./outdoors";
import { project, type Fixture } from "./project";
import { between, chance, count, pick, turned, turns } from "./record-chance";
import { layRoutes } from "./routes";
import type { Town } from "./town";

const whole = ([x, y]: Point): Point => [Math.round(x), Math.round(y)];
const metres = ([x, y]: Point): Point => [x / 10, y / 10];
/**
 * The seeds of the towns to record. Each has lots, wells or paths that few others do, and a mistake
 * in the port shows in at least one of them.
 */
const seeds = [
  14, 21, 68, 147, 184, 197, 247, 308, 332, 393, 450, 456, 637, 660, 965, 977,
  1007, 1061, 1266, 1272, 1317, 1332, 1599, 1667, 1787, 1880, 1899, 2003, 2005,
  2188, 2198, 2201, 2292, 2785, 2831, 2868, 2872, 2917,
];
/**
 * What a town can have that others don't: surveyed paths with a bend, or slanted rows of plain yards
 * round a well. Both have exact lots beside rounded ones. A town with deep lots has room to plant.
 */
type Style = "paths" | "rows" | "deep";
/** What differs between the plain yards of a row */
const sizes = ["width", "depth", "rear"];
/** The seeds of such towns to record, chosen in the same way */
const styled: Record<"paths" | "rows", number[]> = {
  paths: [262, 490, 919, 3642],
  rows: [2, 21, 167, 298, 722, 957, 971, 1028],
};
/** How many of the towns made here are recorded in full */
const FULL = 4;

/**
 * Things that few towns have, each on a lot without a surveyed route, with the seed of a town where
 * it makes a difference
 */
const oddities: [string, number][] = [
  ["narrow yard", 0],
  ["slanted wall", 2],
  ["small garden", 0],
  ["no doors", 0],
  ["door to no street", 0],
  ["no streets", 0],
  ["another street", 0],
];
type Survey = Fixture["layers"]["parcels"][number];
type Structure = Fixture["layers"]["structures"][number];
const middle = (a: Point, b: Point) => move(a, sub(b, a), 0.5);
/** What is wrong with a surveyed route. One with no name fits, and so does a bend. */
const faults = [
  "",
  "",
  "no fence",
  "short",
  "outside",
  "corner",
  "slanted",
  "beside a fence",
  "through a house",
  "another house",
  "no well",
  "to a well",
  "along a lane",
  "no points",
  "fence with no length",
  "blank name of a well",
  "bend",
  "along the boundary",
  "away from a wall",
  "gate inside the lot",
];

/** Two rows of lots that are back to back between two streets, in decimetres */
export function village(seed: number, fault?: string, style?: Style): Fixture {
  const slant = pick(seed, "slant", [
    ...turns,
    [1, 0] as Point,
    unit([20, 1]),
    unit([7, 3]),
  ]);
  const turn = turned(slant, [
    between(seed, "east", 0, 90, 1),
    between(seed, "north", 0, 90, 1),
  ]);
  // A lot that isn't recorded to a decimetre has exact corners.
  const exact = pick(seed, "exact", [...count(11).map(() => false), true]);
  const place = (p: Point, unrounded = exact) =>
    unrounded ? turn(p) : whole(turn(p));
  const parcels: Survey[] = [],
    structures: Structure[] = [];
  const wells: { id: string; kind: "well"; at: Point }[] = [];
  const odd = oddities.some(([name]) => name === fault);
  const deepest = pick(
    seed,
    "rear",
    style === "deep" ? [200, 340, 360] : [180, 200, 220],
  );
  const far = 2 * deepest;
  const lots = fault === undefined ? 4 : fault === "along a lane" ? 2 : 1;
  let end = 0;
  for (const row of [0, 1]) {
    // The second row is the first turned round, and starts at its other end or a little past it.
    let x = 0;
    for (const i of count(lots)) {
      const name = `${row}-${i}`;
      const unrounded =
        !!style &&
        style !== "deep" &&
        pick(seed, `unrounded ${row}`, [false, false, true], i);
      const p = (u: number, v: number) =>
        place(row ? [end - u, far - v] : [u, v], exact || unrounded);
      const ring = (corners: [number, number][]) =>
        corners.map(([u, v]) => p(u, v));
      const random = <T>(purpose: string, list: T[]) =>
        fault === undefined && (style !== "rows" || sizes.includes(purpose))
          ? pick(seed, `${purpose} ${row}`, list, i)
          : (list[0] as T);
      const [none, wide] = [
        undefined,
        60 +
          5 *
            random(
              "width",
              style === "deep" ? [4, -4, 0, 2, 6, 10] : [4, 0, 2, 6, 8, 10],
            ),
      ];
      const use =
        fault === "small garden"
          ? "garden"
          : random("use", [none, none, none, none, "court", "garden"]);
      const width = use === "garden" ? 50 : fault === "narrow yard" ? 35 : wide;
      const depth = random("depth", [90, 80, 100, 110, 140, 150]);
      const rear =
        fault === "small garden"
          ? 8
          : deepest - random("rear", [0, 0, 0, 0, 0, 0, 0, 20]);
      // How much narrower the yard is than the lot is beside the house
      const notch = random("notch", [0, 0, 0, 0, 0, 0, 0, 20, width - 15]);
      const back = random("back", [0, 0, 0, 0, 0, 12]);
      // Along the street, which goes the same way in front of either row
      const start = 100 + (row ? end - x - width : x);
      const lot: Survey = {
        id: name,
        use,
        ring: ring([
          [x, 0],
          [x + width, 0],
          ...(notch
            ? ([
                [x + width, depth],
                [x + width - notch, depth],
              ] as [number, number][])
            : []),
          [x + width - notch, rear + back],
          [x, rear],
        ]),
        frontage: [
          {
            along: row ? "north" : "south",
            side: row ? "right" : "left",
            from: start,
            to: start + width,
          },
        ],
      };
      parcels.push(lot);
      const build = (
        id: string,
        kind: string,
        footprint: Point[],
        more: Partial<Structure> = {},
      ) =>
        structures.push({
          id,
          parcel: name,
          kind,
          footprint,
          height: 700,
          ...more,
        });
      const side = "side gate";
      const surveyed = random("surveyed", [
        ...count(10).map(() => ""),
        "gate",
        "path",
        "fence",
        side,
      ]);
      const inset =
        surveyed === side ? 25 : random("inset", [0, 0, 0, 0, 0, 5, 10, 25]);
      const [west, east] = [x + inset, x + width];
      const front = random("front", [0, 0, 0, 0, 10]);
      if (use !== "garden") {
        const wings: Record<string, [number, number][]> = {
          plain: [
            [east, depth],
            [west, depth + random("tilt", [0, 0, 0, 0, 0, 5])],
          ],
          side: [
            [east, depth],
            [east - 30, depth],
            [east - 30, depth - 30],
            [west, depth - 30],
          ],
          middle: [
            [east, depth - 30],
            [east - 20, depth - 30],
            [east - 20, depth],
            [west + 20, depth],
            [west + 20, depth - 30],
            [west, depth - 30],
          ],
          court: [
            [east, depth],
            [west, depth],
            [west, depth - 20],
            [east - 30, depth - 20],
            [east - 30, depth - 50],
            [west, depth - 50],
          ],
        };
        const { plain, side, middle, court } = wings;
        const kinds = ["house", "small-house", "lodging-house"];
        build(
          `${name}-a`,
          random("kind", ["house", ...kinds, "house", "great-house"]),
          ring([
            [west + (fault === "slanted wall" ? 20 : 0), front],
            [east, front],
            ...(random("wing", [
              plain,
              plain,
              plain,
              plain,
              side,
              middle,
              court,
            ]) ?? []),
          ]),
          {
            floor: random("floor", [undefined, undefined, 0.4]),
            entrances: random("door", [/door|street/.test(fault ?? ""), true])
              ? [
                  {
                    along: row ? "north" : "south",
                    side: row ? "right" : "left",
                    offset: start + 30,
                  },
                ]
              : undefined,
          },
        );
        const behind = surveyed
          ? ""
          : random("behind", ["", "", "", "", "", "cottage", "barn", "house"]);
        if (behind) {
          const [u, v] = [
            x + 5 * random("east", [0, 1, 4]),
            depth + 10 * random("north", [2, 3, 5]),
          ];
          build(
            `${name}-b`,
            behind,
            ring([
              [u, v],
              [u + 40, v],
              [u + 40, v + 30],
              [u, v + 30],
            ]),
          );
        }
      }
      const corner = lot.ring.length - 2;
      const boundary: Segment = [
        at(lot.ring, corner),
        at(lot.ring, corner + 1),
      ];
      const house = structures.find((s) => s.id === `${name}-a`)?.footprint;
      if (house && surveyed && surveyed !== "fence") {
        const [a, b] =
          surveyed === side
            ? [at(house, -1), at(house, 0)]
            : [at(house, 2), at(house, 3)];
        // The survey of a path has points between the recorded corners.
        const door = middle(a, b),
          [x, y] = unit(sub(b, a));
        const end = exit(lot.ring, door, [y, -x]);
        if (end)
          lot.routes = [
            {
              structure: `${name}-a`,
              path: [door, end],
              gate: surveyed !== "path",
            },
          ];
      }
      const fences: Segment[] =
        surveyed === side
          ? [[at(lot.ring, -1), at(lot.ring, 0)]]
          : [boundary, [at(lot.ring, 1), at(lot.ring, 2)]];
      if (surveyed) lot.fences = fences.slice(0, random("fences", [1, 2, 0]));
      const clear = !notch && structures.at(-1)?.id === `${name}-a`;
      const bent =
        style === "paths" && house && clear && !surveyed
          ? pick(seed, `bent ${row}`, ["", "", "gate", "end", "well"], i)
          : "";
      if (bent) {
        const side = [at(house ?? [], 2), at(house ?? [], 3)] as const;
        const door = middle(...side);
        const [a, b] = unit(sub(side[1], side[0]));
        const start = move(door, [b, -a], pick(seed, "start", [12, 20, 35], i));
        // Across the yard to a place that is clear of its sides
        const rest = (width - 25) * chance(seed, `aside ${row}`, i);
        const aside = sub(p(x + 12 + Math.round(rest), 0), p(x + width / 2, 0));
        const over = move(start, aside, 1);
        const end = exit(lot.ring, over, [b, -a]) ?? over;
        const path = [door, start, over];
        lot.routes = [
          {
            structure: `${name}-a`,
            path: bent === "end" ? path : [...path, end],
            gate: bent === "gate",
            well: bent === "well" ? "well-0" : undefined,
          },
        ];
      }
      if (fault !== undefined && !odd && !row && !i)
        Object.assign(lot, broken(fault, name, { x, width, depth, rear, p }));
      x += width;
    }
    if (row) continue;
    end = x + pick(seed, "stagger", [0, 0, 35]);
    if (fault === undefined)
      for (const i of count(pick(seed, "wells", [0, 1, 1, 2])))
        wells.push({
          id: `well-${i}`,
          kind: "well",
          at: place([
            between(seed, `well ${i}`, 20, x - 20, 5),
            deepest + pick(seed, `well across ${i}`, [0, 0, 12, -12, -20, 26]),
          ]),
        });
  }
  // A footprint can begin at any of its corners.
  for (const [i, building] of structures.entries())
    building.footprint = building.footprint.map((_, k) =>
      at(building.footprint, k + pick(seed, "first corner", [0, 0, 3], i)),
    );
  if (fault === "to a well" || fault === "along a lane")
    wells.push({ id: "well", kind: "well", at: place([lots * 40, deepest]) });
  const nodes = (
    [
      ["south-west", -100, -30],
      ["south-east", 600, -30],
      ["north-west", -100, far + 30],
      ["north-east", 600, far + 30],
    ] as const
  ).map(([id, x, y]) => ({ id, at: place([x, y]) }));
  return {
    city: "village",
    reservations: [],
    seeds: Object.fromEntries(structures.map((s, i) => [s.id, seed + i])),
    layers: {
      parcels,
      structures,
      "street-nodes": nodes,
      "street-segments": ["south", "north"].map((id) => ({
        id,
        from: `${id}-west`,
        to: `${id}-east`,
        width: 60,
        works: ["paving"],
      })),
      fortifications: [],
      water: wells,
    },
  };
}

/** The survey of a lot with a route that has a fault */
function broken(
  fault: string,
  name: string,
  {
    x,
    width,
    depth,
    rear,
    p,
  }: {
    x: number;
    width: number;
    depth: number;
    rear: number;
    p: (u: number, v: number) => Point;
  },
): Partial<Survey> {
  const u = x + (fault === "corner" ? 4 : width / 2);
  const door = p(fault === "corner" ? u + 10 : u, depth);
  const path: Record<string, Point[]> = {
    short: [door],
    outside: [door, p(u, rear - 30)],
    slanted: [door, p(u + 30, rear - 60), p(x + width, rear - 40)],
    corner: [door, p(u, rear)],
    "through a house": [door, p(u, 0)],
    // The lane goes on through the lot beside this one.
    "along a lane": [door, p(u, rear - 20), p(u + width, rear - 20)],
    "no points": [],
    "away from a wall": [p(u, depth + 10), p(u, rear)],
    "along the boundary": [door, p(u, rear - 10), p(x + 15, rear), p(u, rear)],
    "gate inside the lot": [door, p(u, rear - 20)],
    bend: [door, p(u, depth + 30), p(x + 15, depth + 30), p(x + 15, rear)],
    "to a well": [door, p(u, rear - 22)],
  };
  const boundary: [Point, Point] = [p(x, rear), p(x + width, rear)];
  return {
    routes: [
      {
        structure: fault === "another house" ? "1-0-a" : `${name}-a`,
        path: path[fault] ?? [door, p(u, rear)],
        gate: !/well|through|along/.test(fault),
        well: fault.startsWith("blank")
          ? ""
          : fault.endsWith("well")
            ? "well"
            : undefined,
      },
    ],
    fences: /lane|points|inside/.test(fault)
      ? undefined
      : fault === "no fence"
        ? [[p(x, rear - 20), p(x + 5, rear - 20)]]
        : fault === "beside a fence"
          ? [boundary, [p(u + 4, depth + 10), p(u + 4, rear - 10)]]
          : fault === "fence with no length"
            ? [boundary, [door, door]]
            : [boundary, [p(x + width, depth), p(x + width, rear)]],
  };
}

/**
 * What the Rust crate reads of a town before its yards are laid out. One that is made here from a
 * seed has walls that few towns have.
 */
function given(fixture: Fixture, seed?: number, oddity?: string) {
  const { layers, held } = align(fixture.layers);
  // The town without its yards
  const town = project({ ...fixture, undressed: true });
  // Before dressTown the lots have no ground patches, but each market hall outside a
  // landmark has a patch of paving. The number of works determines the next work's id.
  const members = new Set(
    fixture.reservations.flatMap((r) =>
      Object.values(r.members).map((m) => m.id),
    ),
  );
  const halls = layers.structures.filter(
    (s) => s.kind === "market-hall" && !members.has(s.id),
  );
  const parcels = layers.parcels.map((lot): Parcel => ({
    id: lot.id,
    ring: lot.ring.map(metres),
    structures: layers.structures
      .filter((s) => s.parcel === lot.id)
      .map((s) => s.id),
    use: lot.use ?? "",
    establishments: [],
  }));
  if (seed !== undefined) vary(town.sites, parcels, seed);
  for (const site of town.sites) {
    if (oddity === "no doors") site.entrances = undefined;
    if (oddity === "no streets") site.streets = undefined;
    for (const entrance of site.entrances ?? []) {
      if (oddity === "door to no street") entrance.match = undefined;
      if (oddity === "another street" && entrance.match)
        entrance.match.street = 9;
    }
  }
  const ponds = town.works.flatMap((w) =>
    "ring" in w && w.kind === "water" && !w.banks ? [w.ring] : [],
  );
  const unaligned = new Set(layers.water.map((w) => w.id));
  const wells = town.works.flatMap((w): Well[] => {
    if (w.kind !== "well" || !("position" in w)) return [];
    const point: Point = [w.position[0], w.position[1]];
    const axis = unaligned.has(w.id) ? wellAxis(point, parcels) : w.axis;
    return [{ id: w.id, point, axis }];
  });
  return {
    parcels,
    surveys: layers.parcels.map(({ id, ring, use, routes, fences }) => ({
      id,
      ring,
      use,
      routes,
      fences,
    })),
    sites: structuredClone(town.sites),
    wells,
    fixed: wells.filter((w) => !unaligned.has(w.id)).map((w) => w.id),
    ponds,
    works: town.works.length - parcels.length + halls.length,
    held: Object.fromEntries(held),
  };
}

function vary(sites: Site[], parcels: Parcel[], seed: number) {
  for (const site of sites) {
    // A house behind another one has a yard too, though it faces no street.
    if (site.id.endsWith("-b") && site.kind === "house")
      site.courtFaces ??= [{ edge: 2, start: 0, end: 4 }];
    // A wall that faces the yard with only part of its length
    for (const face of site.courtFaces ?? []) {
      if (seed % 10 === 4) {
        face.doorOnly = true;
        face.start += 0.5;
      }
      if (seed % 10 === 9) face.end -= 0.5;
    }
    // The walls that stand clear of others, or only part of each
    if (seed % 5 === 1) site.projections = undefined;
    for (const wall of site.projections ?? []) {
      if (seed % 5 === 2) wall.start += 0.5;
      if (seed % 5 === 3) wall.end -= 0.5;
    }
  }
  // It makes no difference if a lot names a building twice.
  const twice = parcels[seed % (parcels.length || 1)]?.structures;
  if (seed % 7 === 1) twice?.push(...twice);
}

const strips = (list: Strip[]) => list.map((s) => [s.shape, s.line]);
const box = (b: { x0: number; x1: number; y0: number; y1: number }) => [
  b.x0,
  b.x1,
  b.y0,
  b.y1,
];
function described(lots: Lot[], sites: Site[], wells: Well[]) {
  const places = (list: Site[]) => list.map((s) => sites.indexOf(s));
  return lots.map((lot) => [
    lot.lot.use,
    lot.ring,
    places(lot.occupants),
    places(lot.nearby),
    lot.surveyed,
    lot.homes.map((h) => [
      sites.indexOf(h.site),
      h.faces.map((f) => [
        f.edge,
        f.start,
        f.end,
        "doorOnly" in f && !!f.doorOnly,
      ]),
      h.axis,
      h.out,
      [h.box.point(1, 2), h.box.along, h.box.across],
      [h.width, h.depth, h.slack, h.limit],
      h.door,
    ]),
    lot.open,
    lot.well && wells.indexOf(lot.well),
    lot.regular,
    lot.fences.map((f) => [f.line, f.kind]),
    lot.lane && [lot.lane.v, ...strips([lot.lane.strip]), lot.lane.end],
    lot.reason,
  ]);
}

export const listed = (works: Town["works"]) =>
  works.map((w) =>
    "ring" in w
      ? [w.id, w.kind, w.ring, w.height, !!w.banks]
      : [
          ...[w.id, w.kind, w.position, w.axis, w.part],
          ...[w.market, w.scale, w.length ?? 0, w.width ?? 0],
        ],
  );

/** What laying the paths can change about the buildings */
export const doors = (sites: Site[]) =>
  sites.map((s) => [
    s.courtDoor,
    !!s.courtDoorOptional,
    s.courtFaces?.map((f) => [f.edge, f.start, f.end, !!f.doorOnly]),
    s.projections?.map((p) => [
      p.edge,
      p.start,
      p.end,
      p.distance,
      p.above,
      p.ground,
    ]),
  ]);

/** Lay out the yards of a town in the order of `dressTown`. */
function layout(town: ReturnType<typeof given>) {
  const { parcels, surveys, sites, wells, ponds, works, held } =
    structuredClone(town);
  const notices: [string, string][] = [];
  const report = (owner: string, message: string) =>
    notices.push([owner, message]);
  const fences = surveys.flatMap((lot) =>
    (lot.fences ?? [])
      .map(([a, b]): Segment => [metres(a), metres(b)])
      .filter(([a, b]) => length(sub(b, a)) > 1e-6),
  );
  const lots = parcels.map((lot, i) =>
    classify(
      lot,
      at(surveys, i),
      sites,
      wells,
      fences,
      new Map(Object.entries(held)),
    ),
  );
  const lanes = layLanes(lots, sites, wells, fences);
  const yards = described(lots, sites, wells);
  const list: Town["works"] = [];
  const { place, patch } = outdoors(list, works, ponds);
  const { reserved, gates } = layRoutes(lots, lanes, wells, patch, report);
  const routes = [
    reserved.map((r) => [r.shape, r.line, r.lot, box(r.box)]),
    gates.map((g) => [g.at, g.axis]),
    lots.map(({ lot, reason }) => [
      lot.access,
      lot.routes?.map((r) => [r.structure, r.path, r.gate, r.well]),
      reason,
    ]),
    doors(sites),
  ];
  layFences(lots, sites, wells, reserved, gates, place, report);
  return {
    lanes: strips(lanes),
    yards,
    routes,
    works: listed(list),
    notices,
  };
}

/** The result of a layout, with hashes unless it is recorded in full, or what is wrong */
function outcome(town: ReturnType<typeof given>, full: boolean) {
  try {
    const found = layout(town);
    if (full) return { found };
    return {
      found: Object.fromEntries(
        Object.entries(found).map(([k, v]) => [k, digest(v)]),
      ),
    };
  } catch (e) {
    return { error: (e as Error).message };
  }
}

/** Lots that are nearly rectangles, from each of their sides */
function plots() {
  return count(120).map((seed) => {
    const [w, h] = [
      between(seed, "width", 20, 120, 1),
      between(seed, "height", 20, 200, 1),
    ];
    const slants = [...turns, unit([20, 1]), unit([7, 3]), unit([50, 1])];
    const turn = turned(pick(seed, "slant", slants), [300, 200]);
    const step = pick(seed, "step", [0, 0, 0, 1, 3]);
    const corners: Point[] = [
      [0, 0],
      [w, 0],
      [w + step, h],
      [0, h],
    ];
    if (seed % 20 === 7) corners.push([-5, h / 2]);
    // Exact corners, or some that are only nearly at a decimetre
    const [off, near] = [seed % 10 === 9, seed % 10 === 3];
    const ring = corners
      .map((p) => metres(off ? turn(p) : whole(turn(p))))
      .map((p): Point => (near ? move(p, [1, 0], 3e-5) : p));
    const x = turned(pick(seed, "slant", slants))(
      pick(seed, "side", [
        [1, 0],
        [0, 1],
        [-1, 0],
        unit([1, 0.01]),
        unit([1, 0.2]),
      ] as Point[]),
    );
    const plot = plotOf(ring, x);
    const p = metres(turn([chance(seed, "u") * w, chance(seed, "v") * h]));
    return [
      ring,
      x,
      p,
      rectangle(ring),
      plot && [
        [plot.x, plot.y, plot.origin, plot.along, plot.across],
        plot.point(1, 2),
        plot.u(p),
        plot.v(p),
        plot.u(plot.point(3, 4)),
      ],
    ];
  });
}

export function layouts(cities: string[]) {
  const made = cities.map((path): Parameters<typeof given> => [
    JSON.parse(readFileSync(path, "utf8")),
  ]);
  if (!cities.length) {
    for (const seed of seeds) made.push([village(seed), seed]);
    for (const style of ["paths", "rows"] as const)
      for (const seed of styled[style])
        made.push([village(seed, undefined, style), seed]);
    for (const [i, fault] of faults.entries())
      made.push([village(i, fault), i]);
    for (const [oddity, seed] of oddities)
      made.push([village(seed, oddity), seed, oddity]);
    // A supplied well has its own direction, and the market hall adds paving before
    // the yards get their first numbered work.
    const market = village(0, "no doors");
    at(market.layers.structures, 0).kind = "market-hall";
    market.works = [
      { id: "fixed", kind: "well", position: [50, 10, 0], axis: [0, -1] },
    ];
    made.push([market]);
    // The first house with this id is on the other side of the lane. The surveyed
    // route fits a face of the second one. Only the first gets the new door.
    const namesakes = village(0, "");
    const houses = namesakes.layers.structures;
    at(houses, 1).id = at(houses, 0).id;
    houses.reverse();
    made.push([namesakes, 1]);
  }
  const towns = made.map((parts, i) => {
    const town = given(...parts);
    return { ...town, ...outcome(town, !!cities.length || i < FULL) };
  });
  return { towns, plots: plots() };
}
