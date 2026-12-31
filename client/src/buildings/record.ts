/**
 * Writes what this folder's functions return, for the tests of the Rust crate `tenure-buildings` to
 * compare with. `bun run record` bundles it and runs it in Node, whose arithmetic is that of
 * Chromium. Bun's differs in the last bit of some lengths.
 *
 * The first argument is the folder to write to. The rest are folders of packages to record instead
 * of the examples in `docs/examples/tileset`. `dist/town`, which `src/prepare.ts` makes, also has a
 * town, and gives the buildings of its sites.
 */
import {
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
  checkBands,
  checkFinishes,
  chooseFinish,
  rarity,
  swap,
  swaps,
  unknownFinishes,
} from "./finishes";
import {
  anticlockwise,
  area,
  at,
  centre,
  clamp,
  clip,
  cm,
  convex,
  cross,
  crosses,
  cut,
  draw,
  edge,
  frame,
  inside,
  length,
  micro,
  move,
  on,
  overlap,
  rectangle,
  sample,
  simple,
  snap,
  sub,
  triangles,
  turn,
  unit,
  weighted,
  word,
} from "./geometry";
import { resolveRows } from "./library";
import { drawings } from "./record-drawings";
import { buildings, type Settled } from "./record-buildings";
import { attempt, box, footprints } from "./record-footprints";
import { openings, type Packaged } from "./record-openings";
import { ranges } from "./record-ranges";
import type {
  Catalogue,
  Dimension,
  Factors,
  NamedRule,
  Point,
  Rule,
  Site,
} from "./types";

const EXAMPLES = "../docs/examples/tileset";
/** How many angles to record at random */
const ANGLES = 300;
const [folder = "../crates/tenure-buildings/tests/recordings", ...folders] =
  process.argv.slice(2);
const isTown = (path: string) => existsSync(`${path}/city.json`);
const packages = folders.filter((path) => !isTown(path));
const towns = folders.filter(isTown);

/**
 * JSON that loses nothing of a number. A number that isn't finite is written as its name in a
 * string, and a negative zero as `-0.0`. Each object in a list has a line of its own.
 */
function json(value: unknown): string {
  if (typeof value === "number") {
    if (Object.is(value, -0)) return "-0.0";
    return Number.isFinite(value) ? `${value}` : `"${value}"`;
  }
  if (Array.isArray(value)) {
    const objects = value.some((v) => v?.constructor === Object);
    return `[${value.map(json).join(objects ? ",\n" : ",")}]`;
  }
  if (typeof value !== "object" || value === null)
    return JSON.stringify(value ?? null);
  const known = Object.entries(value).filter(([, v]) => v !== undefined);
  return `{${known.map(([k, v]) => `${JSON.stringify(k)}:${json(v)}`).join(",")}}`;
}
function write(name: string, value: object) {
  mkdirSync(folder, { recursive: true });
  writeFileSync(`${folder}/${name}.json`, `${json(value)}\n`);
}

/** A repeatable number from 0 up to 1. */
const chance = (seed: number, purpose: string, i = 0) => draw(seed, purpose, i);
const count = (n: number) => Array.from({ length: n }, (_, i) => i);

const drawn: Record<string, Point[]> = {
  house: box(6, 8),
  hall: box(20, 40),
  splayed: [
    [0, 0],
    [6, 0],
    [6, 8],
    [-6, 8],
  ],
  stepped: [
    [0, 0],
    [10, 0],
    [10, 6],
    [4, 6],
    [4, 12],
    [0, 12],
  ],
  pentagon: [
    [0, 0],
    [8, 0],
    [7, 4],
    [5, 7],
    [-1, 5],
  ],
  court: [
    [0, 0],
    [12, 0],
    [12, 9],
    [8, 9],
    [8, 4],
    [4, 4],
    [4, 9],
    [0, 9],
  ],
  notched: [
    [0, 0],
    [8, 0],
    [8, 3],
    [5, 3],
    [5, 5],
    [3, 5],
    [3, 8],
    [0, 8],
  ],
  bow: [
    [0, 0],
    [4, 3],
    [0, 4],
    [3, 0],
  ],
  divided: [
    [0, 0],
    [3, 0],
    [6, 0],
    [6, 8],
    [0, 8],
  ],
  skewed: [
    [0, 0],
    [6, 0.6],
    [7, 10],
    [0.5, 9],
  ],
  bend: [
    [0, 0],
    [12, 0],
    [12, 5],
    [5, 5],
    [5, 9],
    [0, 9],
  ],
  clockwise: box(6, 8).reverse(),
  closed: [...box(6, 8), [0, 0]],
  repeated: [
    [0, 0],
    [5, 0],
    [5, 0],
    [5, 4],
    [0, 4],
  ],
  flat: [
    [0, 0],
    [2, 0],
    [6, 0],
    [4, 0],
  ],
  sliver: [
    [0, 0],
    [9, 0],
    [4, 4e-7],
  ],
  speck: [
    [0, 0],
    [1e-5, 0],
    [0, 1e-5],
  ],
  rounded: [
    [0, 0],
    [6, 0],
    [6 + 4e-7, 8],
    [0, 8],
  ],
  nearly: [
    [0, 0],
    [6, 0],
    [6 + 6e-6, 8],
    [0, 8],
  ],
  comb: count(100).map((i) => [
    i,
    i % 2 ? 9 * chance(i, "tooth") + 1 : -i / 50,
  ]),
  touching: [
    [0, 0],
    [4, 0],
    [2, 2],
    [4, 4],
    [0, 4],
    [2, 2],
  ],
  city: box(7.3, 11.9).map(([x, y]) => [
    51234.7 + 0.8 * x - 0.6 * y,
    -8765.4 + 0.6 * x + 0.8 * y,
  ]),
  segment: [
    [0, 0],
    [3, 4],
  ],
  crossed: [
    [0, 0],
    [2, 2],
    [0, 2],
    [2, 0],
  ],
  doubled: [
    [0, 0],
    [0, 0],
    [6, 8],
  ],
};

/** A ring round a centre, which turns inwards at many of its corners. */
function star(seed: number, corners: number): Point[] {
  const middle: Point = [
    200 * chance(seed, "east") - 100,
    200 * chance(seed, "north") - 100,
  ];
  return count(corners).map((i) => {
    // Once round a square that stands on a corner. Sines can differ between versions of Node.
    const turn = (4 * (i + 0.8 * chance(seed, "turn", i))) / corners;
    const x = Math.abs(turn - 2) - 1,
      y = turn < 2 ? 1 - Math.abs(x) : Math.abs(x) - 1;
    return move(middle, unit([x, y]), 3 + 9 * chance(seed, "reach", i));
  });
}
/** Corners on a small grid in any order, so that edges cross, overlap and meet. */
function tangle(seed: number, corners: number, size = 7): Point[] {
  return count(corners).map((i) => [
    Math.floor(size * chance(seed, "x", i)),
    Math.floor(size * chance(seed, "y", i)),
  ]);
}
for (const seed of count(30))
  drawn[`star-${seed}`] = star(seed, 3 + (seed % 12));
for (const seed of count(3))
  drawn[`crown-${seed}`] = star(seed, 81 + 20 * seed);
for (const seed of count(40))
  drawn[`tangle-${seed}`] = tangle(seed, 4 + (seed % 9));

/** The corners of a ring's triangles, as places in the ring. */
function corners(points: Point[]) {
  return triangles(points).map((t) => t.map((p) => points.indexOf(p)));
}

function ring(name: string, points: Point[]) {
  const reach = Math.max(...points.map((p) => length(sub(p, at(points, 0)))));
  // Half way along an edge, just off it by less and by more than rounding allows, and at large.
  const probes = points.flatMap((p, i): Point[] => {
    if (points.length > 9) return [];
    const along = edge(points, i),
      n = Math.max(length(along), 1),
      half = move(p, along, 0.5);
    const across: Point = [-along[1] / n, along[0] / n];
    const level: Point[] = [
      [p[0] + 1, p[1]],
      [p[0] - 1, p[1]],
    ];
    return [
      p,
      half,
      move(half, across, 4e-7),
      move(half, across, 6e-7),
      ...level,
    ];
  });
  for (const i of count(8))
    probes.push(
      move(at(points, i), [chance(i, "u") - 0.5, chance(i, "v") - 0.5], reach),
    );
  const [first, second] = [unit(edge(points, 0)), unit([2, 1])];
  return {
    name,
    points,
    area: area(points),
    centre: centre(points),
    convex: convex(points),
    rectangle: rectangle(points),
    simple: simple(points),
    lengths: points.map((_, i) => length(edge(points, i))),
    turns: points.map((_, i) => turn(points, i)),
    triangles: corners(points),
    reversed: anticlockwise(points) !== points,
    probes: probes.map((p) => [
      ...p,
      Number(inside(points, p)),
      Number(inside(points, p, false)),
    ]),
    frames: [first, second].map((x) => {
      const { y, origin, along, across, point, u, v } = frame(points, x);
      const p = at(points, 2);
      const values = [point(1.5, 0.25), [u(p), v(p)]];
      return { x, y, origin, along, across, values };
    }),
  };
}

/** Two rings, the second moved so that its first corner is near the first ring's middle. */
function pair(a: string, b: string, i: number) {
  const [p, q] = [drawn[a] ?? [], drawn[b] ?? []];
  const by = move(
    sub(at(p, 0), at(q, 0)),
    [chance(i, "east") - 0.3, chance(i, "north") - 0.3],
    8,
  );
  const moved = q.map((v) => move(v, by, 1));
  const start = at(moved, 0),
    axis = unit(edge(moved, 0));
  return {
    a,
    b,
    by,
    overlap: overlap(p, moved),
    pieces: cut([anticlockwise(p)], anticlockwise(moved)),
    clipped: clip(p, (v) => cross(axis, sub(v, start))),
  };
}

function geometry() {
  const names = Object.keys(drawn);
  const small = names.filter((name) => (drawn[name]?.length ?? 0) < 15);
  const solid = small.filter((name) => simple(drawn[name] ?? []));
  const wild = [Number.NaN, -Infinity, -1, -0, 0, 1, Infinity];
  const values = [
    ...wild,
    0.5,
    -0.5,
    1.0000005,
    -1.0000005,
    0.005,
    1.005,
    -2.675,
    7,
  ]
    .concat(5e-7, -5e-7, 4.9999e-7, 1e-12, 51234.5678915)
    .concat(count(40).map((i) => 200 * chance(i, "value") - 100));
  const vectors: Point[] = [
    [0, 0],
    [-0, 0],
    [3, 4],
    [4.2000003, 5.6000004],
    [3e200, 4e200],
    [1e-170, 1e-170],
    ...wild.flatMap((x) => wild.map((y): Point => [x, y])),
  ];
  for (const i of count(200))
    vectors.push([20 * chance(i, "dx") - 10, 20 * chance(i, "dy") - 10]);
  const segments = count(120).map((i) => {
    const [a, corner, c, d] = tangle(1000 + i, 4) as [
      Point,
      Point,
      Point,
      Point,
    ];
    const b = i % 10 ? corner : a;
    return {
      points: [a, b, c, d],
      on: on(a, b, c),
      crosses: crosses(a, b, c, d),
    };
  });
  write("geometry", {
    values: values.map((v) => [v, micro(v), snap(v), cm(v), clamp(v, -20, 30)]),
    clamps: wild.flatMap((n) =>
      wild.flatMap((low) =>
        wild.map((high) => [n, low, high, clamp(n, low, high)]),
      ),
    ),
    lengths: vectors.map((v) => [...v, length(v)]),
    // The arithmetic of normals, which the drawings take the lengths of
    spatial: vectors.map(([x, y], i) => {
      const z = 20 * chance(i, "dz") - 10;
      return [x, y, z, Math.hypot(x, y, z)];
    }),
    segments,
    tangles: count(300).map((i) => {
      // Those with more than 80 corners are cut up with the help of an index.
      const points =
        i % 50 ? tangle(2000 + i, 5 + (i % 11)) : tangle(i, 85 + i / 25, 40);
      return { points, triangles: corners(points) };
    }),
    // Rings on one grid, which often share corners and parts of edges
    meetings: count(400).flatMap((i) => {
      const [a, b] = [tangle(3000 + i, 3 + (i % 3)), tangle(4000 + i, 3)];
      if (!simple(a) || !simple(b)) return [];
      return [b, a].map((other) => ({
        a,
        b: other,
        overlap: overlap(a, other),
      }));
    }),
    empty: {
      convex: convex([]),
      rectangle: rectangle([]),
      simple: simple([]),
      inside: inside([], [0, 0]),
      overlaps: [overlap([], box(6, 8)), overlap(box(6, 8), [])],
      triangles: triangles([]).length,
      pieces: cut([box(6, 8)], []).length,
    },
    rings: names.map((name) => ring(name, drawn[name] ?? [])),
    pairs: [
      ...small.map((a, i) => pair(a, at(small, i + 7), i)),
      ...solid.flatMap((a, i) =>
        [1, 5].map((n) => pair(a, at(solid, i + n), 100 * n + i)),
      ),
    ],
  });
}

function draws() {
  const keys: Parameters<typeof word>[] = [
    [517742415, "grade"],
    [517742415, "roof.pitch", 0],
    [517742415, "finish.oak"],
    [0, ""],
    [2 ** 32 - 1, "été", 3, 0, 1, 12],
    [1, "row.0.gallery", undefined, 2, undefined, 0],
  ];
  for (const i of count(60))
    keys.push([
      word(i, "seed"),
      `row.${i % 7}.spacing`,
      i % 2 ? i % 3 : undefined,
      i % 3 ? i % 5 : undefined,
      i % 5 ? 1 + (i % 4) : undefined,
      i % 7 ? i : undefined,
    ]);
  const weights = [[1], [3, 1], [1, 3], [0, 5, 0, 2], [65535, 1, 7], [], [0]];
  const dimensions: Dimension[] = [2.5, [2.9, 3.5], [30, 50], [4, 4], [6, 1]];
  const draws = [
    0,
    0.25,
    0.75,
    1 - 2 ** -32,
    ...count(20).map((i) => chance(i, "u")),
  ];
  write("draws", {
    words: keys.map((key) => {
      const [seed, purpose, ...places] = key;
      const known = count(4).map((i) => places[i] ?? null);
      return [seed, purpose, known, word(...key), draw(...key)];
    }),
    weighted: weights.map((w) => ({
      weights: w,
      chosen: draws.map((u) => ({ u, ...attempt(() => weighted(w, u)) })),
    })),
    samples: dimensions.map((dimension) => ({
      dimension,
      values: draws.map((u) => [u, sample(dimension, u)]),
    })),
  });
}

const seeds = count(2000).map((i) => i * 7919);
/** The finish that each seed takes, as its place in the plan. */
function picks(
  catalogue: Catalogue,
  rule: Rule,
  site: object,
  factors: Factors | undefined,
  sampled: number[],
) {
  const names = rule.finishes?.map((f) => f.finish) ?? [];
  return attempt(() =>
    sampled
      .map((seed) =>
        chooseFinish(catalogue, { ...site, seed } as Site, rule, factors),
      )
      .map((name) => names.indexOf(name ?? "")),
  );
}

const plan: Rule = {
  layout: "single",
  storeys: [{ support: "wall", surface: "frame", height: 3 }],
  roof: { family: "flat", surface: "tile" },
};
type Choices = NonNullable<Rule["finishes"]>;
function choices() {
  const colours: Choices = [
    { finish: "cream-brown", weight: 43 },
    { finish: "cream-black", weight: 32 },
    { finish: "ochre-black", weight: 17 },
    { finish: "pink-black", weight: 8 },
    { finish: "red-brown" },
  ];
  const limited: Choices = [
    { finish: "limed", weight: 1000, wall: ["brick"] },
    { finish: "bare", wall: ["timber"], roof: ["tile"] },
    { finish: "blue", weight: 65535, wall: ["timber"], roof: ["tile"] },
  ];
  const banded: Choices = [
    { finish: "bare", weight: 5 },
    { finish: "blue", weight: 5, weights: { poor: 1, rich: 15 } },
  ];
  // The same finish twice always ties, and the first of the two stands.
  const tied: Choices = [
    { finish: "blue" },
    { finish: "bare" },
    { finish: "blue" },
  ];
  // Different finishes that tie for the first seed. JavaScript puts the emoji before the wide
  // letter.
  const level: Choices = [
    { finish: "wide-Ａ", weight: 2413 },
    { finish: "wide-😀", weight: 1735 },
  ];
  const many = count(300).map((i) => ({ finish: `shade-${i}` }));
  const none = Object.fromEntries(colours.map((f) => [f.finish, 0]));
  const cases: [Choices, object, Factors?, number?][] = [
    [colours, {}],
    [colours.toReversed(), {}],
    [colours, {}, { "ochre-black": 300, "pink-black": 400, "cream-brown": 50 }],
    [colours, {}, { "ochre-black": 0, "pink-black": 25, "red-brown": 0 }],
    [colours, {}, { ...none, constructor: 1000 }],
    [colours, {}, { ...none, "red-brown": 1 }],
    [limited, {}],
    [limited, { wall: "brick" }],
    [limited, { wall: "stone" }],
    [limited, { roof: "thatch" }],
    [limited, {}, { bare: 1000, blue: 1 }],
    [banded, { wealthBand: "poor" }],
    [banded, { wealthBand: "rich" }, { bare: 200 }],
    [banded, { wealthBand: "constructor" }],
    [tied, {}],
    [level, {}, {}, 226325],
    [level.toReversed(), {}, {}, 226325],
    [many, {}],
    [[], {}],
    [[{ finish: "constructor" }], {}],
  ];
  const library = {
    finishes: Object.fromEntries(
      [...colours, ...limited, ...level, ...many].map((f) => [f.finish, {}]),
    ),
  };
  return cases.map(([finishes, place, factors, start = 0]) => {
    const site = { wall: "timber", roof: "tile", ...place };
    const rule = { ...plan, finishes };
    const from = seeds.map((seed) => start + seed);
    const chosen = picks({ library } as Catalogue, rule, site, factors, from);
    return { finishes, site, factors, start, ...chosen };
  });
}

/** The finishes of every plan of a catalogue, for each construction and band of wealth. */
function plans(catalogue: Catalogue) {
  const { wall: walls, roof: roofs } = catalogue.materials;
  const sampled = seeds.slice(0, 40);
  return Object.entries(catalogue.buildings).flatMap(([kind, rules]) =>
    rules.flatMap((rule, i) =>
      ("grades" in rule ? rule.grades.map((g) => g.plan) : [rule]).flatMap(
        (plan, j) => {
          if (!plan.finishes) return [];
          const bands = plan.finishes.flatMap((f) =>
            Object.keys(f.weights ?? {}),
          );
          return (rule.when?.wall ?? Object.keys(walls)).flatMap((wall) =>
            (rule.when?.roof ?? Object.keys(roofs)).flatMap((roof) =>
              [undefined, ...new Set(bands)].map((wealthBand) => {
                const site = { wall, roof, wealthBand };
                const chosen = picks(
                  catalogue,
                  plan as Rule,
                  site,
                  {},
                  sampled,
                );
                return { kind, rule: i, plan: j, site, ...chosen };
              }),
            ),
          );
        },
      ),
    ),
  );
}

function read(folder: string, file?: string): Catalogue {
  const json = (name: string) =>
    JSON.parse(readFileSync(`${folder}/${name}`, "utf8"));
  const manifest = json("tileset.json");
  return {
    buildings: json(file ?? manifest.buildings),
    library: manifest.library && json(manifest.library),
    parts: json(manifest.parts),
    materials: json(manifest.materials),
    fallback: manifest.fallback,
    limits: manifest.limits,
  };
}

/** The package and the sites of a town that has been prepared */
function settled(path: string): Settled {
  const json = (name: string) =>
    JSON.parse(readFileSync(`${path}/${name}`, "utf8"));
  const { buildings, library, parts, materials, fallback, limits } =
    json("package.json");
  const town = json("city.json");
  return {
    catalogue: { buildings, library, parts, materials, fallback, limits },
    town,
  };
}

/** The packages, or the examples */
function catalogued() {
  return packages.length
    ? packages.map((path) => read(path))
    : ["france", "rome", "four-storeys"].map((name) =>
        read(EXAMPLES, `${name}.json`),
      );
}

/** The examples as a package that has no library. */
function unfurnished() {
  const copy = mkdtempSync(join(tmpdir(), "tileset-"));
  try {
    cpSync(EXAMPLES, copy, { recursive: true });
    const manifest = JSON.parse(readFileSync(`${copy}/tileset.json`, "utf8"));
    const rest = { ...manifest, library: undefined, buildings: "rome.json" };
    writeFileSync(`${copy}/tileset.json`, JSON.stringify(rest));
    return read(copy);
  } finally {
    rmSync(copy, { recursive: true });
  }
}

/** Catalogues with faults, and others that show how names are looked up. */
function made(): [string, Catalogue][] {
  const base = read(EXAMPLES);
  const sprite = {
    surface: "frame",
    region: "stud",
    size: [1, 1] as Point,
    pivot: [0, 0] as Point,
  };
  const stud: Catalogue["parts"][string] = {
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
  const regions = {
    stud: { origin: [0, 0] as Point, size: [8, 8] as Point },
  };
  const finished = (...finishes: Choices): Rule => ({ ...plan, finishes });
  const banded = (...bands: string[]) =>
    finished(
      { finish: "pink" },
      { finish: "blue", weights: Object.fromEntries(bands.map((b) => [b, 2])) },
    );
  const sound: Catalogue = {
    ...base,
    parts: {
      stud,
      post: { ...stud, stretch: ["y", "x"] },
      sill: { ...stud, size: [2, 1, 0.1] },
      raised: {
        ...stud,
        clearance: [
          [0, 0, 0],
          [1, 1, 0.2],
        ],
      },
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
    buildings: { house: [finished({ finish: "pink" })] },
  };
  // The names of a mesh's materials can be any text, and the weights any whole number.
  const unusual: Catalogue = {
    ...sound,
    parts: {
      ...sound.parts,
      post: {
        ...stud,
        near: {
          path: "post.glb",
          triangles: 2 ** 32,
          bindings: {
            "a},{b": "frame",
            "-0": "pink",
            "7": "frame",
            NaN: "pink",
          },
          colourScale: 1,
          attributes: [],
        },
      },
    },
    buildings: {
      house: [
        {
          grades: [
            { weight: 2 ** 32, plan },
            { weight: Number.MAX_SAFE_INTEGER, plan },
          ],
          weights: { rich: [2 ** 40, 1] },
        },
      ],
    },
    limits: { near: 2 ** 32, middle: Number.MAX_SAFE_INTEGER, materials: 5 },
  };
  const wall = ["timber"];
  const faulty: Catalogue = {
    ...sound,
    buildings: {
      barn: [
        {
          grades: [
            {
              weight: 1,
              plan: finished(
                { finish: "pink", wall },
                { finish: "blue", wall },
                { finish: "pink", wall },
              ),
            },
          ],
        },
      ],
    },
    library: {
      finishes: {
        pink: {
          surfaces: { frame: "plain", tile: "slate" },
          parts: { stud: "sill", post: "constructor", sill: "raised" },
        },
        red: { surfaces: { frame: "blank", tile: "blank" } },
      },
    },
  };
  // The bands of the roofs use regions of the roofs' surface.
  const roof = { ...plan.roof, band: "course" };
  const ridged: Catalogue = {
    ...sound,
    buildings: {
      house: [
        {
          ...plan,
          roof,
          layout: "ranges",
          ranges: { rearStoreys: 1, rearRoof: { ...roof, band: "ridge" } },
        },
        {
          ...finished({ finish: "pink", wall }),
          when: { wall },
          // No band
          roof: { ...plan.roof, band: "" },
        },
      ],
    },
    library: { finishes: { pink: { surfaces: { tile: "pink" } } } },
  };
  const grades = [1, 1].map((weight) => ({ weight, plan }));
  const bands: Catalogue = {
    ...sound,
    buildings: {
      house: [
        banded("rich", "wealthy"),
        { grades, weights: { poor: [2], middling: [2, 1], rich: [1, 2, 3] } },
      ],
      barn: [
        {
          grades: [{ weight: 1, plan: banded("poor", "constructor") }],
          weights: { rich: [1], grand: [2] },
        },
      ],
    },
  };
  const row = {
    edge: "principal",
    storey: 1,
    spacing: 2,
    pier: 0.3,
    sill: 1,
    head: 2,
    shape: "flat",
    part: "window",
  } as const;
  const windows = {
    ...row,
    storey: "upper",
    spacing: [1, 2] as Point,
  } as const;
  const door = { ...row, spacing: [2, 3] as Point, shop: true };
  const rows = (rows: NamedRule["rows"]): NamedRule => ({ ...plan, rows });
  const named: Catalogue = {
    ...sound,
    buildings: {
      house: [
        {
          grades: [
            { weight: 1, plan: rows(["ground", windows, "front", "ground"]) },
          ],
        },
        rows([row, "empty"]),
        plan,
      ],
    },
    library: {
      rows: {
        ground: [door],
        front: [{ ...door, sill: 1 }, windows],
        empty: [],
      },
    },
  };
  const misnamed: Catalogue = {
    ...sound,
    buildings: {
      house: [
        rows([row, "constructor"]),
        { grades: [{ weight: 1, plan: rows(["shops"]) }] },
      ],
    },
  };
  return Object.entries({
    sound,
    unusual,
    faulty,
    ridged,
    bands,
    named,
    misnamed,
  }).concat([["bare", { ...misnamed, library: undefined }]]);
}

function catalogues() {
  const read_: [string, Catalogue][] = packages.length
    ? packages.map((path, i) => [`package-${i}`, read(path)])
    : [
        ...["france", "rome", "four-storeys"].map(
          (name): [string, Catalogue] => [name, read(EXAMPLES, `${name}.json`)],
        ),
        ["unfurnished", unfurnished()],
        ...made(),
      ];
  const bands = ["poor", "middling", "rich"];
  const factors = { pink: 1000, ochre: 250, constructor: 0 };
  write("catalogues", {
    bands,
    factors,
    catalogues: read_.map(([name, catalogue]) => ({
      name,
      catalogue,
      resolved: attempt(() => resolveRows(catalogue)),
      bandFaults: checkBands(catalogue, bands),
      finishFaults: checkFinishes(catalogue),
      unknown: unknownFinishes(catalogue, factors),
      materials: Object.values(catalogue.parts).flatMap(({ near }) =>
        "bindings" in near ? Object.entries(near.bindings) : [],
      ),
      plans: plans(catalogue),
    })),
  });
}

function finishes() {
  const words = [0, 1, 2, 2 ** 31 - 1, 2 ** 31, 2 ** 32 - 1, 741889083];
  words.push(...count(100).map((i) => word(i, "rarity")));
  const library: Catalogue["library"] = {
    finishes: {
      grey: {
        surfaces: { oak: "grey", grey: "pine" },
        parts: { window: "shutter", closed: "window" },
      },
    },
  };
  const states = {
    vacant: { window: "closed", closed: "absent", shutter: "closed" },
    derelict: { oak: "black", grey: "black" },
  };
  const names = ["window", "closed", "shutter", "oak", "grey", "constructor"];
  const cases = [undefined, "grey", "constructor"].flatMap((finish) =>
    [
      {},
      { vacant: true },
      { derelict: true },
      { vacant: true, derelict: true },
    ].map((site) => ({ finish, site })),
  );
  const text =
    '{"b":0,"10":1,"a":2,"9":3,"01":4,"4294967294":5,"4294967295":6,"-1":7,"0":8}';
  write("finishes", {
    order: { text, keys: Object.keys(JSON.parse(text)) },
    scores: words.map((w) => [w, Number(rarity(w))]),
    choices: choices(),
    library,
    states,
    swaps: cases.map(({ finish, site }) => {
      const { parts, surfaces } = swaps(
        { library } as Catalogue,
        site as Site,
        { ...plan, states },
        finish,
      );
      const swapped = names.map((n) => [n, swap(parts, n), swap(surfaces, n)]);
      return { finish, site, parts, surfaces, swapped };
    }),
  });
}

/** The plans of the packages, or of the examples */
function planned(): Packaged[] {
  return catalogued().flatMap((catalogue) => {
    const plans = Object.values(resolveRows(catalogue)).flatMap((rules) =>
      rules.flatMap((rule) =>
        "grades" in rule ? rule.grades.map((g) => g.plan) : [rule],
      ),
    );
    return plans.map((rule) => ({
      parts: catalogue.parts,
      surfaces: catalogue.materials.surfaces,
      rule,
      swaps: (site) => {
        const chosen = attempt(() => chooseFinish(catalogue, site, rule));
        return swaps(catalogue, site, rule, chosen.result);
      },
    }));
  });
}

function numbers() {
  const angles = [0, -0, 1e-9, 1e-30, 0.6743, 0.6744, Math.PI / 4, 1.5707963]
    .concat(Number.NaN, Infinity, -1, 2, 3.5, 100)
    .concat(count(ANGLES).map((i) => (Math.PI / 2) * chance(i, "angle")));
  const tangents = [0, -0, 1e-30, 0.4375, 0.6875, 1.1875, 2.4375, 1e19, 1e300]
    .concat(Number.NaN, Infinity, -Infinity, -0.7)
    .concat(count(ANGLES).map((i) => chance(i, "a") / chance(i, "b")));
  const halves = [
    0.5,
    -0.5,
    1.5,
    -1.5,
    2.5,
    0.49999999999999994,
    2 ** 52 + 1,
  ].concat(-0.2, 3.49, 1e300, Infinity, Number.NaN);
  write("numbers", {
    tan: angles.map((n) => [n, Math.tan(n)]),
    atan: tangents.map((n) => [n, Math.atan(n)]),
    round: halves.map((n) => [n, Math.round(n)]),
  });
}

geometry();
draws();
finishes();
catalogues();
numbers();
write("footprints", footprints(drawn));
const packaged = planned();
const rules = packaged.map((p) => p.rule);
write("ranges", ranges(drawn, rules, packages.length ? rules : undefined));
write("openings", openings(drawn, packaged, packages.length > 0));
write("drawings", drawings(drawn, packaged, packages.length > 0));
const given = [
  ...packages.map((path) => ({ catalogue: read(path) })),
  ...towns.map(settled),
];
const all = given.length
  ? given
  : catalogued().map((catalogue) => ({ catalogue }));
write("buildings", buildings(drawn, all, given.length > 0));
