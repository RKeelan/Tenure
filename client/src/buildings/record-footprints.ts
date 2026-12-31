/**
 * What `record.ts` records of the footprints. A list stands for the fields of a Rust type, in their
 * order.
 */
import {
  allowance,
  type Footprint,
  matches,
  orient,
  selects,
  type Side,
  sides,
  type Span,
  split,
} from "./footprint";
import {
  at,
  edge,
  length,
  move,
  Rejection,
  simple,
  unit,
  word,
} from "./geometry";
import type { Edge, Point, Roof, Rule, Site, Storey, When } from "./types";

export function attempt<T>(f: () => T) {
  try {
    return { result: f() };
  } catch (e) {
    return { error: (e as Error).message, rejected: e instanceof Rejection };
  }
}

export type Rings = Record<string, Point[]>;
export function box(w: number, d: number): Point[] {
  return [
    [0, 0],
    [w, 0],
    [w, d],
    [0, d],
  ];
}
/** Whether something is true, as 1 or 0 */
const flag = (b: unknown) => Number(!!b);
const span = (s: Span) => [
  s.start,
  s.end,
  s.edge,
  s.offsets,
  s.neighbour,
  flag(s.shared),
  s.top,
  flag(s.principal),
  s.street,
  flag(s.court),
  flag(s.doorOnly),
];
export const side = (s: Side) => [
  s.a,
  s.b,
  s.axis,
  s.out,
  s.length,
  s.spans.map(span),
];
type Box = Omit<Footprint["box"], "point" | "u" | "v">;
export const frame = (b: Box) => [b.x, b.y, b.origin, b.along, b.across];

/** Rings that are awkward to divide or to roof */
export const AWKWARD: Rings = {
  // The cuts from its inner corner leave slivers.
  pinched: [
    [2, 0.0002],
    [2.0001, 1.0002],
    [2.0002, 2],
    [0.0001, 1.0002],
    [2.0001, 0.0001],
  ],
  // The cut from its inner corner ends at another corner.
  meeting: [
    [0, 0],
    [8, 0],
    [8, 3],
    [5, 3],
    [5, 7],
    [1, 7],
    [0, 3],
  ],
  // The middle of its roof is outside it, apart from one end.
  hook: [
    [0, 0],
    [12, 0],
    [12, 3],
    [2, 3],
    [2, 6],
    [12, 6],
    [12, 9],
    [0, 9],
  ],
  // Both cuts from its inner corner are at the same angle to its front. It is clockwise, so the
  // first edge of the site is the second at that corner.
  valley: [
    [0, 8],
    [4, 5],
    [8, 8],
    [8, 0],
    [0, 0],
  ],
};

/** What a lot has round it. The edges are those of a ring with four corners or more. */
export const SURROUNDINGS = [
  "open",
  "street",
  "corner",
  "terrace",
  "court",
  "yard",
  "backland",
  "blocked",
] as const;
function surround(
  ring: Point[],
  around: (typeof SURROUNDINGS)[number],
): Partial<Site> {
  if (around === "open") return {};
  // Part of an edge, from one share of its length to another
  const part = (i: number, from = 0, to = 1) => {
    const total = length(edge(ring, i % ring.length));
    return { edge: i % ring.length, start: from * total, end: to * total };
  };
  const road = { segment: "road", side: "left", piece: 0 } as const;
  const street = { ...part(0), ...road, margins: [0, 5] as Point };
  const right = { ...part(0), distance: [2, 2] as Point, above: 0 };
  const stop = { segment: "road", side: "left", offset: 1 } as const;
  // Four metres by three on the right of the first edge, from a distance out
  const court = (near: number) =>
    [
      [0, near],
      [0, 3],
      [4, 3],
      [4, near],
    ].map(([x = 0, y = 0]): Point => {
      const [a, b] = unit(edge(ring, 0));
      return move(move(at(ring, 0), [a, b], x), [b, -a], y);
    });
  // Lists of points that aren't rings, clear of the footprint
  const faulty: Point[][] = [
    [[0, 0]],
    [
      [0, 0],
      [4, 0],
      [4, 0],
      [4, 3],
    ],
    [
      [0, 0],
      [3, 3],
      [0, 3],
      [3, 0],
    ],
  ];
  const away = move(at(ring, 0), [-300, 0], 1);
  switch (around) {
    case "street":
      return { streets: [street], projections: [right] };
    case "backland":
      return {
        shared: [
          { ...part(0, 0.3, 0.6), top: 1 },
          part(1, 0.2, 0.8),
          part(3, 0.2, 0.8),
        ],
      };
    case "yard":
      return {
        streets: [street],
        courts: [court(0.3)],
        projections: [right],
      };
    case "corner":
      return {
        streets: [
          street,
          { ...street, ...part(1, 0.2, 0.9) },
          { ...street, ...part(1, 0.5, 0.5) },
          { ...street, edge: 99 },
        ],
        entrances: [
          { stop },
          { stop, match: { street: 1, distance: part(1, 0.3).start } },
        ],
        shared: [{ ...part(2, 0.2, 0.8), top: 4 }],
        projections: [
          { ...right, distance: [1.5, 0.3], above: 2 },
          { ...right, ...part(1, 0, 0.6), ground: -1 },
          { ...right, ...part(1, 0.6, 1), distance: [0.7, 0.9] },
        ],
      };
    case "terrace":
      return {
        streets: [street],
        shared: [{ ...part(1), top: 30 }, part(3, 0.25, 0.5), part(0, 0.9, 1)],
        projections: [
          { ...right, distance: [0.6, 0.6] },
          { ...right, ...part(1) },
          { ...right, ...part(2), above: 5 },
        ],
      };
    default:
      return {
        streets: [{ ...street, ...part(3) }],
        courts: [
          [],
          ...faulty.map((corners) => corners.map((p) => move(p, away, 1))),
          court(around === "court" ? 0 : -1),
        ],
        courtFaces: [
          part(0, 0, 0.75),
          { ...part(2), doorOnly: true },
          { ...part(1, 0.1, 0.4), doorOnly: false },
        ],
        projections: [
          { ...right, ...part(3) },
          { ...right, ...part(0), distance: [0, 0.4] },
        ],
      };
  }
}

export function lots(rings: Rings, some: (i: number) => boolean) {
  return Object.entries(rings).flatMap(([name, points], i) =>
    SURROUNDINGS.flatMap((around, j): Site[] => {
      const k = i * SURROUNDINGS.length + j;
      if (!some(k)) return [];
      // Half of them stand at an angle, a long way from the origin.
      const [x, y] = unit([3, 1 + (i % 5)]);
      const turned = points.map(([a, b]): Point => [
        700 + x * a - y * b,
        y * a + x * b - 90,
      ]);
      const ring = k % 2 && points.length < 80 ? turned : points;
      return [
        {
          id: `${name}-${around}`,
          kind: "house",
          seed: word(k, "lot"),
          ring,
          floor: k % 3 ? 0 : 1.35,
          height: 8,
          roof: k % 4 ? "tile" : "thatch",
          wall: "timber",
          ...(ring.length ? surround(ring, around) : {}),
        },
      ];
    }),
  );
}

export const roof: Roof = { family: "flat", surface: "tile" };
export const storey: Storey = {
  height: [2.4, 3.4],
  support: "wall",
  surface: "stone",
  repeat: true,
};
export const single: Rule = { layout: "single", storeys: [storey], roof };
export const ranged: Rule = { ...single, layout: "ranges" };
export const divided = (split: object): Rule => ({
  ...ranged,
  ranges: {
    rearStoreys: 1,
    split: {
      minimumDepth: 7,
      fraction: [0.4, 0.7],
      front: [3, 9],
      minimumRear: 2,
      ...split,
    },
  },
});

const WHENS: When[] = [
  {},
  { wall: ["brick", "timber"] },
  { wall: ["brick"] },
  { roof: ["thatch"] },
  { roof: [] },
  { party: "any" },
  { party: "none" },
  { shape: "rectangle" },
  { shape: "convex-quad" },
  { shape: "convex" },
  { shape: "concave" },
  { front: [6, 10] },
  { depth: [8, 9] },
  { width: [0, 6] },
  { length: [8, 40] },
  { height: [8, 8] },
  { height: [8.000001, 9] },
  { front: [0, 100], depth: [0, 100], width: [0, 100], length: [0, 100] },
];
const SPLITS: Rule[] = [
  { ...single, layout: "hall" },
  ranged,
  divided({}),
  divided({ minimumRear: 5 }),
  divided({ minimumDepth: 8 }),
  // The cut misses the footprint, runs along its front, and runs along its back.
  divided({ front: [-3, -1] }),
  divided({ front: [0, 0], minimumRear: -1 }),
  divided({ front: [100, 200], minimumRear: -1000 }),
];
const EDGES: Edge[] = ["principal", "open", "street", "court", "shared"];

/** The walls of a range, what each part of them is for, and how far each can project */
function faces(f: Footprint, rings: Point[][], range: number) {
  const found = attempt(() => sides(f, rings, range));
  const walls = found.result ?? [];
  const wide: [number, number, number, number, Point?, Point?][] = [
    [3, 0, 1, 0],
    [1, 0, 1, 0],
    [9, 0.1, 0.6, 2.5],
    [6, 0.5, 1.2, 0, [0.1, 0.25], [1, 1.25]],
    [2, 0.6, 0.6, 0],
  ];
  return {
    ...found,
    ...(found.result && { result: walls.map(side) }),
    selects: walls.flatMap((wall) =>
      wall.spans.map((s) =>
        EDGES.flatMap((e) => [
          flag(selects(s, e)),
          flag(selects(s, e, 4)),
          flag(selects(s, e, 4, 0.5)),
        ]),
      ),
    ),
    allowances: walls.map((wall) =>
      wide.map(([z, from, to, clearance, used, rate]) =>
        allowance(
          f.site,
          wall,
          z,
          from * wall.length,
          to * wall.length,
          clearance,
          used,
          rate,
        ),
      ),
    ),
  };
}

/** What is worked out for the footprint of the lot at a place in the list */
function footprint(f: Footprint, i: number) {
  const pieces = SPLITS.map((rule, j) => {
    const rings = attempt(() => split(f, rule));
    // The walls are long, so they are recorded for some of the plans on each lot.
    if ((i + j) % 5 || (rings.result?.length ?? 0) < 2) return rings;
    return {
      ...rings,
      walls: rings.result?.map((_, k, all) => faces(f, all, k)),
    };
  });
  const elsewhere: Point[] = [
    [-50, -50],
    [-40, -50],
    [-45, -40],
  ];
  const bare = { ...f, spans: f.spans.map(() => []) };
  return {
    spans: f.spans.map((list) => list.map(span)),
    outline: f.outline,
    front: f.front,
    frame: frame(f.box),
    quad: f.quad,
    depth: f.depth,
    matches: WHENS.map((when) => flag(matches(f, when))),
    walls: faces(f, [f.outline], 0),
    pieces,
    faults: [faces(f, [elsewhere], 0), faces(bare, [f.outline], 0)],
  };
}

export function footprints(rings: Rings) {
  const sound = Object.entries(rings).filter(([, points]) => simple(points));
  const faulty = Object.entries(rings).filter(([, points]) => !simple(points));
  const small = sound.filter(([, points]) => points.length < 15);
  // Those that differ most in what they need, in all surroundings
  const names = ["house", "stepped", "notched", "divided", "clockwise"];
  const main = small.filter(([name]) => names.includes(name));
  const rest = small.filter(([name]) => !names.includes(name));
  const vast = { vast: 1e160, endless: 1e308 };
  const wrong = {
    ...Object.fromEntries(faulty),
    empty: [],
    ...Object.fromEntries(
      Object.entries(vast).map(([name, n]): [string, Point[]] => [
        name,
        [
          [-n, -n],
          [n, -n],
          [n, n],
          [-n, n],
        ],
      ]),
    ),
  };
  // Three streets whose lengths are all infinite, so that the first edge is the front
  const { house = [] } = rings;
  const endless = lots({ house }, (i) => i === 0).map((lot): Site => ({
    ...lot,
    id: "house-endless",
    streets: [2, 0, 1].map((edge) => ({
      edge,
      start: -1e308,
      end: 1e308,
      segment: "road",
      side: "left",
      piece: 0,
      margins: [0, 5],
    })),
  }));
  const all = [
    ...lots(AWKWARD, (i) => i % 3 === 0),
    ...lots(Object.fromEntries(main), () => true),
    ...lots(Object.fromEntries(rest), (i) => i % 9 === 0),
    ...lots(wrong, (i) => i % SURROUNDINGS.length === 0),
    ...endless,
  ];
  return {
    whens: WHENS,
    splits: SPLITS,
    lots: all.map((site, i) => ({
      site,
      ...attempt(() => footprint(orient(site), i)),
    })),
  };
}
