/**
 * Writes what `drawTown` returns, for the tests of the Rust crate `tenure-town` to compare with.
 * `bun run record:town` bundles it and runs it in Node, whose arithmetic is that of Chromium.
 *
 * The first argument is the folder to write to. The rest are folders of prepared towns, such as
 * `dist/town`, to record instead of the ones made here. A list stands for the fields of a Rust
 * type, in their order.
 */
import { readFileSync } from "node:fs";
import type { Detail, Part, Point, Site, Vector } from "./buildings";
import { draw, move } from "./buildings/geometry";
import { digest, DRAWN, SURFACES } from "./buildings/record-drawings";
import { attempt, box } from "./buildings/record-footprints";
import { write } from "./buildings/record-json";
import { part, plan, row } from "./buildings/record-openings";
import type { Storey } from "./buildings/types";
import { drawTown, type Placement, type VertexData } from "./geometry";
import { type Channel, endWalls } from "./ground";
import type { Subject } from "./detail";
import type { Package, Reservation, Town, Work } from "./town";

const [folder = "../crates/tenure-town/tests/recordings", ...folders] =
  process.argv.slice(2);

interface Case {
  /** Places in the lists of packages and towns */
  package: number;
  town: number;
  detail?: Detail;
  /** Whether to record the drawing in full, and not only hashes of it */
  whole?: boolean;
}

/** A buffer in 64 bits, or as the client gives it to the graphics card */
const buffer = (b: VertexData, narrow?: boolean) => [
  ...[b.position, b.normal, b.uv, b.colour, b.band, b.opening, b.lining].map(
    (list = []) => (narrow ? Array.from(new Float32Array(list)) : list),
  ),
  b.index,
  (b.spans ?? []).map((s) => [s.start, s.end, s.subject, s.detail]),
];
const placement = ({ part, mesh, selection, reveal }: Placement) => [
  part.position,
  part.axis,
  part.scale,
  part.opening && [part.opening.width, part.opening.head - part.opening.sill],
  reveal && [reveal.depth, reveal.lining],
  mesh.path,
  mesh.triangles,
  Object.entries(mesh.bindings),
  mesh.colourScale,
  mesh.attributes,
  selection && [selection.subject, selection.detail],
];
const subject = (s: Subject) => [s.min, s.max, s.height, s.market];

function drawing({ buffers, instances, failures, subjects }: Drawn) {
  const placed = instances.map(placement);
  const seen = subjects.map(subject);
  return {
    buffers: Array.from(buffers, ([surface, b]) => ({
      surface,
      corners: b.position.length / 3,
      hash: digest(buffer(b)),
      narrow: digest(buffer(b, true)),
    })),
    placements: [placed.length, digest(placed)],
    failures,
    subjects: [seen.length, digest(seen)],
  };
}
type Drawn = ReturnType<typeof drawTown>;
const whole = ({ buffers, instances, subjects }: Drawn) => [
  Array.from(buffers.values(), (b) => buffer(b)),
  instances.map(placement),
  subjects.map(subject),
];

const mesh = (path: string, bindings: Record<string, string>) => ({
  path,
  triangles: 12,
  bindings,
  colourScale: 1.25,
  attributes: ["skyVis" as const],
});
/** A part with a mesh at each distance. Its clearance isn't even on both sides. */
const solid = (name: string, size: Vector, low: Vector): Part => ({
  ...part(size, ["x", "z"], [low, [size[0], size[1], size[2]]]),
  near: mesh(`${name}-near.glb`, { body: "stone", 7: "oak", 2: "tile" }),
  middle: mesh(`${name}-middle.glb`, { body: "stone" }),
});
const framed: Storey = {
  height: 2.6,
  support: "frame",
  surface: "oak",
  repeat: true,
  pattern: { surface: "frame", base: 0.25, cells: [0, 2, 1, 3, 3] },
};
const reveal = {
  depth: 0.15,
  lining: [0.8, 0.6, 0.4] as Vector,
  backing: "face",
  panes: true,
} as const;
const model = (name: string, revision: string) => ({
  revision,
  near: mesh(`${name}-near.glb`, { walls: "stone" }),
  middle: mesh(`${name}-middle.glb`, { walls: "stone" }),
});
const flat = { family: "flat", surface: "tile" } as const;
const PACKAGE = {
  id: "village",
  buildings: {
    // Their near drawings have bands and openings that are set back, and their middle ones don't.
    cottage: [
      plan(
        [row({ reveal })],
        [{ at: "roof", part: "chimney", offset: [0, 0, 0.5] }],
        {
          storeys: [framed],
          reductions: ["bands", "reveals"],
          limits: { near: 140 },
          roof: flat,
        },
      ),
    ],
    house: [
      {
        ...plan([], [], {
          roof: flat,
          reductions: ["reveals"],
          limits: { near: 40 },
          finishes: [{ finish: "limed" }, { finish: "dark" }],
        }),
        rows: ["windows"],
      },
    ],
    barn: [plan([], [], { when: { wall: ["mud"] } })],
    broken: [plan([], [], { roof: flat, finishes: [{ finish: "mauve" }] })],
  },
  library: {
    rows: {
      windows: [
        row({
          spacing: 3,
          part: "casement",
          reveal: { ...reveal, panes: false },
        }),
      ],
    },
    finishes: {
      limed: { surfaces: { brick: "lining" } },
      dark: { surfaces: { brick: "board" } },
    },
  },
  parts: {
    ...DRAWN,
    arch: solid("arch", [4, 3, 2], [-1, -0.5, -0.25]),
    well: solid("well", [1.5, 2, 1.5], [-0.5, 0, -1]),
    mat: solid("mat", [3, 0.2, 5], [0, 0, 0]),
    flag: solid("flag", [0.5, 0.75, 0.5], [0, 0, 0]),
  },
  materials: {
    roof: { tile: "tile" },
    wall: { brick: "brick" },
    surfaces: {
      ...SURFACES,
      glass: { repeat: [1, 1] },
      frame: { repeat: [1, 1] },
      water: { repeat: [4, 4] },
      ground: { repeat: [6, 5] },
      earth: {},
      mud: { repeat: [2.5, 1.5] },
    },
  },
  fallback: { roof: "slate", wall: "stone", ground: "stone" },
  limits: { near: 5000, middle: 5000, materials: 20 },
  works: {
    bridge: {
      draw: { operation: "repeat", part: "arch", spacing: 4, maximum: 5 },
    },
    fence: {
      draw: { operation: "repeat", part: "arch", spacing: 4, maximum: 4.1 },
    },
    endless: {
      draw: { operation: "repeat", part: "arch", spacing: 0, maximum: 5 },
    },
    well: { draw: { operation: "place", part: "well" } },
    panel: { draw: { operation: "place", part: "lancet" } },
    lost: { draw: { operation: "place", part: "nothing" } },
    square: { draw: { operation: "cover", surface: "brick" } },
    pond: { draw: { operation: "cover", surface: "water" } },
  },
  landmarks: { models: { abbey: model("abbey", "one") } },
} as unknown as Package;

const site = (id: string, kind: string, rest: Partial<Site> = {}): Site => ({
  id,
  kind,
  seed: 7,
  ring: box(6, 8),
  floor: 0,
  height: kind === "cottage" ? 2.6 : 3,
  roof: "tile",
  wall: "brick",
  storeys: 1,
  // Parts can project from every wall.
  projections: [0, 1, 2, 3].map((edge) => ({
    edge,
    start: 0,
    end: 12,
    distance: [1.5, 1.5],
    above: 0,
  })),
  ...rest,
});
const town = (rest: Partial<Town>): Town => ({
  city: "village",
  ruleset: "village",
  sites: [],
  works: [],
  reservations: [],
  ...rest,
});
const shift = (ring: Point[], by: Point): Point[] =>
  ring.map((p) => move(p, by, 1));
const area = (kind: string, ring: Point[], height = 0, banks?: boolean) => ({
  id: kind,
  kind,
  // The client tells rivers apart by their rings, and a file never has one ring twice.
  ring: ring.slice(),
  height,
  banks,
});
type Placeable = Exclude<Work, { ring: Point[] }>;
const object = (kind: string, rest: Partial<Placeable> = {}): Work => ({
  id: `${kind}-1`,
  kind,
  position: [3.3, -12.1, 0.2],
  axis: [0.6, 0.8],
  ...rest,
});
const NOTCHED: Point[] = [
  [0, 0],
  [8, 0],
  [8, 3],
  [5, 3],
  [5, 5],
  [3, 5],
  [3, 8],
  [0, 8],
];
/** It crosses itself. */
const BOW: Point[] = [
  [0, 0],
  [4, 3],
  [0, 4],
  [3, 0],
];
const reservation = (
  key: string,
  revision: string,
  members: string[],
): Reservation => ({
  key,
  revision,
  owner: `${key}-${revision}`,
  position: [30.5, 40.25, 0.1],
  members: Object.fromEntries(
    members.map((id) => [id, { id, storeys: 1, floor: 0, area: 48 }]),
  ),
  threshold: {
    id: "gate",
    at: [30, 40, 0],
    out: [0, -1],
    serves: members,
    stop: { along: "road", side: "left", offset: 3 },
  },
});

const channel = (
  start: Point,
  axis: Point,
  length: number,
  width: number,
): Point[] => {
  const across: Point = [-axis[1], axis[0]];
  const end = move(start, axis, length);
  return [start, end, move(end, across, width), move(start, across, width)];
};
const river = (ring: Point[], level: number) =>
  area("water", ring, level, true);
const terrain = (surface: string, a: Vector[], b: Vector[]) => ({
  surface,
  a,
  b,
});
const LINES: [Vector[], Vector[]] = [
  [
    [0, 0, 0.1],
    [7, 1, 0.4],
    [13, 0.5, -1.2],
    [13, 0.5, 2],
  ],
  [
    [0, 5, 0],
    [7, 6, 1.4],
    [13, 5.5, -1],
    [13, 9, 2],
  ],
];

const VILLAGE = town({
  plain: ["barn"],
  finishes: { limed: 0 },
  surfaces: { paving: "slate", square: "mud", yard: "mud" },
  sites: [
    site("cottage", "cottage", { ring: shift(box(6, 8), [20.1, 3.7]) }),
    site("house", "house", { floor: 0.3, seed: 9 }),
    site("inn", "house", { ring: shift(box(7, 5), [-24, 30]), seed: 4 }),
    site("lodge", "cottage", { ring: shift(box(6, 5), [-12, 30]), seed: 3 }),
    site("barn", "barn"),
    site("shed", "shed", { ring: shift(box(3, 4), [-9.4, 2.2]) }),
    site("gone", "cottage", { stage: "removed" }),
    site("church", "house", { ring: shift(box(6, 9), [30, 40]), height: 14 }),
    site("cloister", "house", {
      ring: shift(box(12, 9), [36, 41]),
      floor: 1,
      height: 11,
    }),
  ],
  reservations: [
    reservation("abbey", "two", ["house"]),
    reservation("abbey", "one", ["church", "cloister"]),
    reservation("priory", "one", ["house"]),
    reservation("abbey", "one", ["house", "nobody"]),
  ],
  works: [
    area("paving", shift(box(20, 5), [1.3, -9.7]), 0.02),
    object("bridge", { length: 13.9, width: 3 }),
    area("square", NOTCHED),
    area("yard", shift(NOTCHED, [9.1, 0]).reverse(), 0.1),
    area("earth", box(3, 3)),
    area("pond", shift(NOTCHED, [-20.2, -7.3]), -0.6),
    river(channel([-40, 60], [1, 0], 90, 17), -2.5),
    river(channel([10, 110], [0, -1], 90, 11), -1.8),
    object("well"),
    object("decoration", { part: "mat", market: "weekly", scale: [1, 1, 0.5] }),
    object("decoration", { part: "well", market: "" }),
    object("fence", { length: 8.3, width: 0.5, axis: [1, 0] }),
  ],
  terrain: [terrain("ground", ...LINES), terrain("water", ...LINES)],
});

/** A direction, which turns from south through east to north as `t` goes up from 0 */
const heading = (t: number): Point => {
  const n = 1 + t * t;
  return [(2 * t) / n, (t * t - 1) / n];
};
/** Rivers that cross at any angle, some of them level, with a pond and some ground */
function waters(i: number): Town {
  const chance = (purpose: string, j = 0) => draw(i, purpose, j);
  const between = (low: number, high: number, purpose: string, j = 0) =>
    low + (high - low) * chance(purpose, j);
  const point = (size: number, purpose: string, j = 0): Point => [
    between(-size, size, `${purpose}.east`, j),
    between(-size, size, `${purpose}.north`, j),
  ];
  const count = 1 + (i % 4);
  const rivers = Array.from({ length: count }, (_, j) => {
    const axis = heading(between(-3, 3, "angle", j));
    const level = -Math.ceil(between(0, 4, "level", j)) * 0.7;
    const length = between(30, 90, "length", j);
    const start = move(point(12, "start", j), axis, -length / 2);
    return river(
      channel(start, axis, length, between(4, 25, "width", j)),
      level,
    );
  });
  const pond = [-3, -1.2, -0.4, 0.3, 1, 4, 12]
    .slice(i % 3)
    .map((t, j) => move([0, 0], heading(t), between(2, 14, "radius", j)));
  const line = (name: string) =>
    [0, 1, 2].map((j): Vector => [
      ...point(9, name, j),
      between(-2, 2, `${name}.height`, j),
    ]);
  return town({
    works: [area("water", i % 2 ? pond : pond.reverse(), -0.5), ...rivers],
    terrain: [terrain("earth", line("a"), line("b"))],
  });
}

const works = (...works: Work[]) => town({ works });
const LEVEL = channel([0, 0], [1, 0], 40, 12);
const TOWNS: Town[] = [
  // Grounds and waters with something unusual about them
  works(
    river(LEVEL, -2),
    river(channel([15, 40], [0, -1], 70, 9), -2),
    river(channel([25, 40], [0, -1], 70, 9), 0.5),
    river(LEVEL, -2),
  ),
  works(river(LEVEL, -0.04), river(channel([15, 40], [0, -1], 70, 9), 0)),
  // One beside another, one that overlaps it by less than can matter, and one that touches its end
  works(
    river(LEVEL, -2),
    river(channel([0, 12], [1, 0], 40, 12), -3),
    river(channel([0, -11.9999999999], [1, 0], 40, 12), -3),
    river(channel([0, 6], [-0.6, 0.8], 40, 12), -3),
  ),
  // The corner of one is just inside the bank of another.
  works(
    river(LEVEL, -2),
    river(channel([20, 11.99999], [0.6, 0.8], 40, 12), -3),
  ),
  works(river([...LEVEL.slice(0, 2), [44, 6], ...LEVEL.slice(2)], -2)),
  works(river(LEVEL.slice().reverse(), -2), river(LEVEL, -3)),
  works(
    ...[[], box(3, 3).slice(0, 1), box(3, 3).slice(0, 2)].flatMap((ring) => [
      area("earth", ring),
      area("water", ring),
    ]),
    area("water", [...box(3, 3), [0, 0]]),
    area("mud", [...NOTCHED, [0, 0]]),
    area("water", shift(box(3, 3), [-7, -9])),
    area("mud", BOW),
    area("water", BOW),
  ),
  town({
    terrain: [
      terrain("ground", [], []),
      terrain("mud", LINES[0].slice(0, 1), LINES[1].slice(0, 1)),
      // Flat, upright and without an area. Nothing in the package says how large earth is.
      terrain("earth", LINES[0], LINES[0]),
      terrain("earth", LINES[0].slice(2), LINES[1].slice(2)),
      terrain("unknown", LINES[1], LINES[0]),
    ],
  }),
  // Works
  works(
    object("well", { part: "", market: "weekly" }),
    object("square", { part: "arch", scale: [2, 1.5, 0.5] }),
    object("well", { part: "flag" }),
    // The bridge of 10 m comes to exactly two and a half times its spacing.
    ...[0.4, 4, 5.9, 10, 14.5, 20.6].flatMap((length) => [
      object("bridge", { length, width: 2.5 }),
      object("fence", { length, width: 2.5 }),
    ]),
    ...["mat", "flag", "arch"].map((part) => object("decoration", { part })),
    object("decoration", { part: "mat", scale: [0.5, 30, 0.7] }),
  ),
  // Two sites with one id, and a landmark without members
  town({
    sites: [
      site("church", "house"),
      site("church", "house", { ring: shift(box(4, 4), [-20, 9]), height: 9 }),
    ],
    reservations: [
      reservation("abbey", "one", ["church"]),
      reservation("abbey", "one", []),
    ],
  }),
  // Structures whose footprints are unsound
  town({
    plain: ["house"],
    sites: [
      site("empty", "house", { ring: [] }),
      site("crossed", "shed", { ring: box(6, 8).reverse().slice(1) }),
    ],
  }),
  // Faults
  works(area("nothing", box(3, 3))),
  works(river(LEVEL.slice(0, 3), -2)),
  works(river(LEVEL, -2), river([], -2)),
  works(object("nothing")),
  works(object("square")),
  works(object("lost")),
  works(object("panel")),
  works(object("decoration", { part: "nothing" })),
  // The part has a mesh only from close by.
  works(object("decoration", { part: "window" })),
  // This one has a mesh only from further away.
  works(object("decoration", { part: "casement" })),
  works(object("bridge")),
  works(object("bridge", { length: 5 })),
  works(object("bridge", { length: -5, width: 1 })),
  town({ terrain: [terrain("earth", LINES[0], LINES[1].slice(1))] }),
  town({ sites: [site("cottage", "cottage"), site("broken", "broken")] }),
  ...Array.from({ length: 48 }, (_, i) => waters(i)),
];

const channels = ({ works }: Town): Channel[] =>
  works.flatMap((w) =>
    "banks" in w && w.banks ? [{ ring: w.ring, level: w.height }] : [],
  );
/** The walls at the ends of each river of a town */
const walls = (town: Town) => {
  const all = channels(town);
  return all.map((channel) =>
    attempt(() =>
      endWalls(
        channel,
        all.filter((c) => c !== channel),
      ).map(({ p, q, top }) => [p, q, top]),
    ),
  );
};

const made: Case[] = [
  { package: 0, town: 0, whole: true },
  { package: 0, town: 0, detail: "near" },
  { package: 0, town: 0, detail: "middle" },
  ...TOWNS.map((_, i) => ({ package: 0, town: i + 1 })),
  // Each level has its own meshes.
  ...TOWNS.flatMap((t, i): Case[] => {
    const only = (part: string) =>
      t.works.some((w) => "part" in w && w.part === part);
    const at = (detail: Detail) => [{ package: 0, town: i + 1, detail }];
    if (only("window")) return at("near");
    return only("casement") ? at("middle") : [];
  }),
];
const read = (path: string) => JSON.parse(readFileSync(path, "utf8"));
const packages: Package[] = folders.length
  ? folders.map((path) => read(`${path}/package.json`))
  : [PACKAGE];
const towns: Town[] = folders.length
  ? folders.map((path) => read(`${path}/city.json`))
  : [VILLAGE, ...TOWNS];
const cases = folders.length
  ? folders.flatMap((_, i): Case[] =>
      [undefined, "near" as const, "middle" as const].map((detail) => ({
        package: i,
        town: i,
        detail,
      })),
    )
  : made;
write(folder, "towns", {
  packages,
  towns,
  cases: cases.map((c) => {
    const pkg = packages[c.package],
      town = towns[c.town];
    if (!pkg || !town) throw Error("Unknown town");
    const drawn = attempt(() => drawTown(pkg, town, c.detail));
    const { result } = drawn;
    return {
      ...c,
      whole: c.whole && result && whole(result),
      ...(result ? { result: drawing(result) } : drawn),
    };
  }),
  walls: towns.map(walls),
});
