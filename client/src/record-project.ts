/** Whole surveys and the towns that project makes from them, for record-prepare.ts. */
import { readFileSync } from "node:fs";
import { at } from "./buildings/geometry";
import { project, type Fixture } from "./project";
import { parts } from "./record-land";
import { village } from "./record-layouts";
import { box, fixture, row, straightTown } from "./town-fixtures";

function empty(): Fixture {
  return {
    city: "plain",
    seeds: {},
    reservations: [],
    layers: {
      parcels: [],
      structures: [],
      water: [],
      fortifications: [],
      "street-nodes": [],
      "street-segments": [],
    },
  };
}

/** The junction at the origin has a radius of one metre, so its corners give the sines and cosines. */
function crossing() {
  const f = empty();
  f.layers["street-nodes"] = [
    { id: "west", at: [-140, 0] },
    { id: "middle", at: [0, 0] },
    { id: "north", at: [-17, 101] },
    { id: "east", at: [531, 39] },
  ];
  f.layers["street-segments"] = [
    { id: "lane", from: "west", to: "middle", width: 12 },
    {
      id: "bend",
      from: "middle",
      to: "north",
      width: 20,
      via: [
        [0, 0],
        [10, 55],
      ],
    },
    { id: "path", from: "north", to: "east", width: 60, works: ["paving"] },
    {
      id: "river",
      from: "middle",
      to: "east",
      width: 41,
      via: [[182, 49]],
      works: ["paving", "bridge"],
    },
    {
      id: "survey",
      from: "east",
      to: "north",
      width: 81,
      surveyed: true,
      via: [[735, -291]],
    },
  ];
  return f;
}

function waters() {
  const f = empty();
  f.layers.water = [
    {
      id: "main",
      kind: "river",
      line: [
        [-500, -80],
        [600, 80],
      ],
      width: 180,
    },
    {
      id: "branch",
      kind: "river",
      line: [
        [0, 500],
        [10, 20],
      ],
      width: 110,
      level: -0.8,
    },
  ];
  f.works = [
    {
      id: "pond",
      kind: "water",
      ring: [
        [10, 20],
        [12, 30],
        [16, 25],
        [20, 29],
        [18, 21],
      ],
      height: -1.2,
    },
    { id: "pool", kind: "water", ring: box(30, 30, 40, 40), height: 1 },
  ];
  return f;
}

function walls() {
  const f = empty();
  f.layers.fortifications = [
    {
      kind: "town-wall",
      id: "south",
      width: 18,
      line: [
        [0, 0],
        [400, 0],
      ],
    },
    {
      kind: "gate",
      id: "second",
      on: { along: "south", offset: 310, side: "centre" },
    },
    { kind: "tower", id: "corner", at: [400, 0] },
    {
      kind: "town-wall",
      id: "east",
      width: 28,
      line: [
        [400, 0],
        [400, 300],
      ],
    },
    {
      kind: "gate",
      id: "first",
      on: { along: "south", offset: 90, side: "centre" },
    },
    { kind: "tower", id: "middle", at: [400, 150] },
  ];
  return f;
}

/** A reserved house takes its floor and storeys from the reservation, and its neighbour uses the rules. */
function reserved() {
  const f = fixture();
  f.ruleset = {
    id: "other",
    society: { wealth_bands: [] },
    settlements: {
      works: [
        {
          id: "house",
          form: {
            storeys: { least: { value: 2 }, most: 4 },
            wall: { default: "brick" },
            roof: { default: "slate" },
          },
        },
      ],
    },
  };
  f.reservations.push({
    key: "hall",
    revision: "1",
    owner: "a",
    position: [2, -3, 0],
    members: { hall: { id: "a", storeys: 2, floor: 0.65, area: 72 } },
    threshold: {
      id: "door",
      at: [2, -3, 0],
      out: [0, 1],
      serves: ["a"],
      stop: { along: "road", side: "right", offset: 20 },
    },
  });
  f.bands = { b: "rich" };
  f.seeds.b = 0xffffffff;
  Object.assign(at(f.layers.structures, 1), {
    wall: "timber",
    roof: "tile",
    floor: 1.2,
    courtLevel: -0.7,
  });
  f.layers.establishments = [
    {
      id: "oven",
      kind: "bakery",
      structure: "b",
      frontage: { edge: 2, bay: 1 },
    },
    { id: "stall", kind: "market", parcel: "left" },
  ];
  f.layers.finishes = [
    { id: "one", finish: "paint", factor: 3 },
    { id: "two", finish: "plain", factor: 0 },
    { id: "three", finish: "paint", factor: 2 },
  ];
  f.views = { Door: [2, 1, -3, 0, 2, -8] };
  f.markets = [{ label: "Fair", groups: ["weekly"] }];
  f.surfaces = { lane: "dust" };
  f.plain = ["tower", "keep"];
  f.blocks = [
    { id: "block", kind: "tower", height: 7, ring: box(25, 6, 31, 12) },
  ];
  f.terrain = [
    {
      surface: "grass",
      a: [
        [0, 0, 0],
        [1, 0, 0],
      ],
      b: [
        [0, 1, 1],
        [1, 1, 1],
      ],
    },
  ];
  // The supplied terrain takes precedence even over an invalid river.
  f.layers.water = [
    {
      kind: "river",
      id: "stream",
      width: 0,
      line: [
        [0, 0],
        [0, 0],
      ],
    },
  ];
  return f;
}

/** A rear house sees only the passage beside the mill. The stops include both ends and two beyond. */
function passage() {
  const f = fixture();
  f.undressed = true;
  const { structures, parcels } = f.layers;
  const mill = at(structures, 0);
  mill.kind = "mill";
  // The street is one decimetre from the lot. Its stops can extend beyond the claim.
  at(parcels, 0).ring = box(0, -210, 60, -31);
  mill.footprint = box(0, -115, 40, -31);
  const rear = at(structures, 1);
  rear.parcel = mill.parcel;
  rear.footprint = box(0, -185, 60, -115);
  rear.entrances = [-1, 0, 50, 83, 200, 201].map((offset) => ({
    along: "road",
    side: "centre",
    offset,
  }));
  at(parcels, 0).frontage = [
    { along: "road", side: "centre", from: 0, to: 60 },
  ];
  return f;
}

function sharp(depth: number) {
  const f = straightTown();
  f.undressed = true;
  const { parcels, structures } = f.layers;
  const lot = at(parcels, -1);
  const house = at(structures, -1);
  lot.ring[0] = [1000, -130 - depth];
  lot.ring[1] = [1077 - 0.75 * depth, -130 - depth];
  f.layers.parcels = [lot];
  f.layers.structures = [house];
  return f;
}

function market() {
  const f = fixture();
  at(f.layers.structures, 0).kind = "market-hall";
  for (const kind of ["cemetery", "market-place"]) {
    f.layers.structures.push({
      id: kind,
      kind,
      parcel: "square",
      footprint: box(300, 50, 400, 110),
      height: 0,
    });
  }
  f.layers.water.push({ kind: "well", id: "spring", at: [140, -180] });
  return f;
}

/** The two ends of the bent street are equally far from the stop at the bend. */
function tied() {
  const f = fixture();
  f.undressed = true;
  f.layers["street-nodes"] = [
    { id: "west", at: [0, 0] },
    { id: "east", at: [90, -210] },
  ];
  at(f.layers["street-segments"], 0).via = [[90, 0]];
  f.layers.parcels.length = f.layers.structures.length = 1;
  at(f.layers.parcels, 0).frontage = [
    { along: "road", from: 0, to: 300, side: "right" },
  ];
  at(f.layers.structures, 0).entrances = [
    { along: "road", side: "centre", offset: 90 },
  ];
  return f;
}

function surveys() {
  const reversed = walls();
  reversed.layers.fortifications.reverse();
  const bend = row(0.31, 920, 4);
  bend.undressed = true;
  const offset = row(1.73, Infinity, -2);
  offset.undressed = true;
  const ground = waters();
  ground.terrain = [];
  const dry = market();
  dry.undressed = true;
  // Neither a wall of zero length nor a street piece whose length rounds to zero
  // should add an interval to the front of a house.
  const repeated = fixture();
  repeated.undressed = true;
  at(repeated.layers.structures, 0).footprint.splice(2, 0, [60, -30]);
  const short = fixture();
  short.undressed = true;
  at(short.layers["street-segments"], 0).via = [[0.3, 0]];
  at(short.layers.parcels, 0).ring = box(-10, -210, 60, -30);
  // The sign of the well's coordinate survives, but the centre of the view is positive zero.
  const origin = empty();
  origin.layers.water = [{ id: "well", kind: "well", at: [-0, 50] }];
  // At this distance the tolerance for a tower on a wall is less than a step between floats.
  const distant = empty();
  distant.undressed = true;
  const east = 4e10;
  distant.layers.fortifications = [
    {
      id: "north",
      kind: "town-wall",
      width: 16,
      line: [
        [east, 0],
        [east, 300],
      ],
    },
    {
      id: "east",
      kind: "town-wall",
      width: 16,
      line: [
        [east, 0],
        [east + 300, 0],
      ],
    },
    { id: "corner", kind: "tower", at: [east, 0] },
  ];
  const sloped = fixture();
  at(sloped.layers.parcels, 0).ring = [
    [0, -210],
    [30, -210],
    [60, -150],
    [60, -30],
    [0, -30],
  ];
  return [
    empty(),
    crossing(),
    walls(),
    reversed,
    waters(),
    ground,
    reserved(),
    market(),
    dry,
    passage(),
    tied(),
    sloped,
    sharp(39),
    sharp(40),
    straightTown(),
    bend,
    offset,
    village(21, undefined, "rows"),
    repeated,
    short,
    origin,
    distant,
  ];
}

function failures() {
  const missing = fixture();
  missing.seeds = {};
  const unknown = fixture();
  at(unknown.layers["street-segments"], 0).from = "nowhere";
  const lot = fixture();
  at(lot.layers.structures, 1).parcel = "gone";
  const well = fixture();
  well.layers.water = [{ id: "bad", kind: "well", at: [60, -90] }];
  const river = waters();
  river.layers.water = [
    {
      id: "drain",
      kind: "river",
      width: 3,
      line: [
        [0, 0],
        [0, 0],
      ],
    },
  ];
  const gate = walls();
  gate.layers.fortifications.push({
    kind: "gate",
    id: "third",
    on: { along: "south", offset: 93, side: "centre" },
  });
  const lone = empty();
  lone.layers.fortifications = [{ id: "tower", kind: "tower", at: [10, 10] }];
  const angle = walls();
  angle.layers.fortifications.push(
    {
      id: "slant",
      kind: "town-wall",
      width: 20,
      line: [
        [400, 300],
        [500, 400],
      ],
    },
    { id: "tower", kind: "tower", at: [400, 300] },
  );
  const zero = fixture();
  at(zero.layers["street-segments"], 0).to = "west";
  return [missing, unknown, lot, well, river, gate, lone, angle, zero];
}

function recorded(fixture: Fixture, fails: boolean, known = false) {
  const notices: [string, string][] = [];
  const catalogue = known ? parts : undefined;
  try {
    const town = project(fixture, catalogue, (owner, message) =>
      notices.push([owner, message]),
    );
    if (!fails) return { fixture, parts: catalogue, town, notices };
  } catch (e) {
    if (!fails) throw e;
    return { fixture, error: (e as Error).message };
  }
  throw Error("Expected a projection failure");
}

export function projects(cities: string[]) {
  if (cities.length)
    return cities.map((path) =>
      recorded(JSON.parse(readFileSync(path, "utf8")), false),
    );
  // The clearance of a known well leaves less room for a bench beside the other well.
  const wells = empty();
  wells.walkStairs = true;
  wells.layers.fortifications = [
    {
      id: "wall",
      kind: "town-wall",
      line: [
        [0, 200],
        [400, 200],
      ],
      width: 20,
    },
  ];
  wells.layers.water = [
    { id: "first", kind: "well", at: [10, 0] },
    { id: "second", kind: "well", at: [10, -31] },
  ];
  return [
    ...surveys().map((f) => recorded(f, false)),
    ...failures().map((f) => recorded(f, true)),
    recorded(wells, false),
    recorded(wells, false, true),
  ];
}
