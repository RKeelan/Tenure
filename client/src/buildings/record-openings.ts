/**
 * What `record.ts` records of the openings, the galleries and the parts. A list stands for the
 * fields of a Rust type, in their order.
 */
import { isDeepStrictEqual } from "node:util";
import type { Swaps } from "./finishes";
import { orient } from "./footprint";
import { at, edge, length, move, unit, word } from "./geometry";
import { type Location, type Opening, planOpenings } from "./openings";
import { type Attachment, planParts } from "./parts";
import { planRanges } from "./ranges";
import {
  attempt,
  divided,
  type Rings,
  roof,
  single,
} from "./record-footprints";
import type {
  Catalogue,
  Entrance,
  Gallery,
  Part,
  Placement,
  Point,
  Row,
  Rule,
  Site,
  Storey,
  Vector,
} from "./types";

/** A package's parts and surfaces, and one of its plans */
export interface Packaged {
  parts: Catalogue["parts"];
  surfaces: Catalogue["materials"]["surfaces"];
  rule: Rule;
  swaps: (site: Site) => Swaps;
}

const location = (o: Location) => [o.range, o.side, o.edge, o.level, o.bay];
function opening(o: Opening, rule: Rule) {
  return [
    location(o),
    rule.rows?.indexOf(o.row),
    o.part,
    o.centre,
    o.width,
    o.sill,
    o.head,
    o.out,
    o.entrance,
    // The client takes an empty name for none.
    o.establishment || undefined,
  ];
}
function attachment(a: Attachment, openings: Opening[]) {
  const place = a.opening && openings.indexOf(a.opening);
  return [
    location(a),
    a.role,
    a.id,
    a.position,
    a.axis,
    a.scale,
    place,
    a.flashing,
  ];
}

export function part(
  size: Vector,
  stretch: Part["stretch"],
  [low, high]: Part["clearance"] = [
    [-size[0] / 2, 0, -size[2]],
    [size[0] / 2, size[1], 0.05],
  ],
): Part {
  const face = { surface: "oak", region: "face" };
  const drawing: Part["near"] = { ...face, size: [1, 1], pivot: [0, 0] };
  return {
    size,
    stretch,
    clearance: [low, high],
    near: drawing,
    middle: drawing,
  };
}
const ROD: Part["clearance"] = [
  [0, 0, 0],
  [0, 2.5, 0],
];
export const PARTS: Record<string, Part> = {
  window: part([1, 1.2, 0.1], ["x", "y"]),
  casement: part([0.8, 1.2, 0.1], []),
  lancet: part([0.6, 1, 0.1], ["y"]),
  strip: part([1, 1.2, 0.1], ["x"]),
  door: part([1, 2, 0.1], ["x", "y"]),
  oak: part([1, 2, 0.1], []),
  surround: part(
    [1, 1, 0.1],
    ["x", "y"],
    [
      [-0.6, 0, 0],
      [0.6, 1.1, 0.08],
    ],
  ),
  sign: part(
    [0.4, 0.6, 0.8],
    [],
    [
      [-0.2, -0.1, 0],
      [0.2, 0.6, 0.8],
    ],
  ),
  chimney: part(
    [0.8, 2, 0.6],
    [],
    [
      [-0.4, -0.5, -0.3],
      [0.4, 1.5, 0.3],
    ],
  ),
  // Narrow enough to be at the end of a wall
  post: part([0.2, 2.5, 0.2], ["y"], ROD),
  rod: part([0.2, 2.5, 0.2], [], ROD),
  // The client takes a width of 0 for none.
  nil: part([0, 2.4, 0.1], [], ROD),
};
export const row = (fields: Partial<Row>): Row => ({
  edge: "principal",
  storey: 1,
  spacing: 2.2,
  pier: 0.3,
  sill: 1,
  head: 2.2,
  shape: "flat",
  part: "window",
  ...fields,
});
const stall = row({
  edge: "street",
  sill: 0,
  head: 2.4,
  spacing: [2.4, 3.2],
  part: "door",
  shop: true,
});
const reserve = { at: "entrance", width: 1, part: "door" } as const;
export const shop: Row = { ...stall, reserve };
export const upper = row({
  edge: "open",
  storey: "upper",
  spacing: [1.4, 2.6],
});
const court = row({ edge: "court", sill: 0, head: 2, part: "oak" });
export const gallery = (fields: Partial<Gallery>): Row => ({
  ...upper,
  edge: "street",
  part: "lancet",
  sill: 0.8,
  head: 2,
  minimumWidth: 0.4,
  gallery: {
    depth: 0.7,
    support: "joists",
    clearance: 2.2,
    inset: 0.2,
    margin: 0.25,
    surface: "oak",
    choices: [{ weight: 1, form: "open" }],
    ...fields,
  },
});
/** The left half is walled in. */
const half: Partial<Gallery> = {
  choices: [{ weight: 1, form: "partial", position: "left", fraction: 0.5 }],
};
export const partial = (
  position?: "left" | "centre" | "right",
  fraction?: number,
): Row =>
  gallery({
    door: "door",
    choices: [
      { weight: 1, form: "enclosed" },
      { weight: 5, form: "partial", position, fraction },
    ],
  });

const floors: Storey = {
  height: 3,
  support: "wall",
  surface: "brick",
  repeat: true,
};
export const plan = (
  rows: Row[],
  placements: Placement[] = [],
  rest: Partial<Rule> = {},
): Rule => ({
  ...single,
  storeys: [floors],
  roof: { ...roof, family: "gable", pitch: 35, overhang: 0.3 },
  rows,
  placements,
  ...rest,
});
const fittings: Rule["fittings"] = {
  baker: [
    { at: "shop", part: "sign", offset: [0, 2.45, 0] },
    { at: "opening", part: "sign", offset: [0, 2.45, 0], edge: "street" },
    { at: "roof", part: "chimney", offset: [1, 0, 0.4] },
  ],
  smith: [{ at: "bay", part: "post", storey: 1 }],
};
const flat: Partial<Rule> = { roof };
const jettied: Partial<Rule> = {
  storeys: [
    { ...floors, repeat: false },
    {
      ...floors,
      jetty: { edge: "street", mode: "perpendicular", distance: 0.5 },
    },
  ],
};

/** A plan, its number of storeys, the lots that it is tried on, and the replacements for its parts */
type Trial = [Rule, number, string, Swaps["parts"]?];

/** Which openings a plan has, and where */
const ROWS: Trial[] = [
  [plan([row({}), upper]), 3, "open clockwise"],
  [plan([row({}), upper]), 2, "open", [{ window: "casement" }]],
  [plan([row({})]), 1, "open", [{ window: "strip" }, { strip: "lancet" }]],
  [plan([row({ surround: "" })]), 1, "open"],
  // Rows above one another
  [
    plan([
      row({ sill: 1, head: 2 }),
      row({ sill: 2.2, head: 2.8, spacing: 1.7 }),
      row({ sill: 0, head: 0.9, spacing: 1.3 }),
    ]),
    1,
    "open",
  ],
  [
    plan([
      row({ edge: "open", spacing: 4.3, part: "lancet" }),
      row({ edge: "open", sill: 1.8, head: 2.8, spacing: 1.1, pier: 0.1 }),
    ]),
    1,
    "notched",
  ],
  // The last of these has too little room at its wall's ends for all the openings that it asks for.
  [plan([row({ part: "strip", minimumWidth: 0.9, spacing: 0.5 })]), 1, "open"],
  [plan([row({ part: "casement", margin: 1.5, spacing: 0.5 })]), 1, "open"],
  [
    plan([{ ...shop, part: "oak", head: 2, margin: 1.5, spacing: 1 }]),
    1,
    "street",
  ],
  // Shared walls, above the neighbour and clear of it
  [
    plan([
      row({ edge: "shared", storey: 2, clearance: 0.5 }),
      row({ edge: "shared", sill: 2.2, head: 2.9 }),
      row({ edge: "open" }),
    ]),
    2,
    "joined",
  ],
  [
    plan([row({ edge: "shared", sill: 2.2, head: 2.9, clearance: 0.5 })]),
    1,
    "joined",
  ],
  // Doors
  [plan([shop]), 1, "crowded unmatched beside beaded pair"],
  [plan([shop, shop]), 1, "street"],
  [plan([{ ...shop, edge: "open" }]), 1, "past fringe beaded"],
  [plan([shop, { ...upper, edge: "street", reserve }]), 2, "street"],
  [plan([{ ...shop, margin: 1.5, surround: "surround" }]), 1, "street"],
  [plan([{ ...shop, part: "oak", head: 2, minimumCount: 6 }]), 1, "street"],
  [plan([{ ...shop, minimumCount: 4 }]), 1, "street part"],
  [plan([{ ...shop, minimumCount: 5 }]), 1, "street"],
  [
    plan([
      { ...shop, reserve: { ...reserve, width: 1.2, part: "oak" }, head: 2 },
    ]),
    1,
    "street",
  ],
  [plan([{ ...shop, reserve: { ...reserve, part: "nil" } }]), 1, "street"],
  [plan([{ ...shop, reserve: { ...reserve, part: "gate" } }]), 1, "street"],
  // Doors onto a court
  [
    plan([court, { ...upper, edge: "court" }]),
    2,
    "mid end tight yard off beyond",
  ],
  [plan([court, { ...court, storey: "upper" }]), 2, "mid"],
  [plan([court, row({ edge: "court" })]), 1, "mid"],
  [plan([court, court]), 1, "mid"],
  [plan([{ ...court, part: "door", minimumWidth: 1.2 }]), 1, "mid"],
  [plan([{ ...court, minimumWidth: 1.2 }]), 1, "mid"],
  [plan([{ ...court, margin: 1.5 }]), 1, "tight mid"],
  // Openings over those below
  [plan([shop, { ...upper, align: "below" }]), 3, "street"],
  [plan([shop, { ...upper, align: "pairs", minimumWidth: 0.2 }]), 2, "street"],
  [plan([shop, { ...upper, align: "pairs", minimumWidth: 0.9 }]), 2, "street"],
  [
    plan([
      { ...stall, spacing: 3.5 },
      { ...upper, edge: "street", part: "lancet", head: 2, spacing: 14 },
      { ...upper, edge: "street", align: "below" },
    ]),
    2,
    "avenue",
  ],
  // Openings that don't fit their storey, and parts that don't fit their openings
  [plan([row({ head: 3.2 })]), 1, "open"],
  [plan([row({ sill: 2.2 })]), 1, "open"],
  [plan([row({ part: "casement", head: 2.3 })]), 1, "open"],
  [plan([row({ part: "strip", surround: "oak" })]), 1, "open"],
  [plan([row({ part: "lancet", surround: "casement" })]), 1, "open"],
];
const GALLERIES: Trial[] = [
  [plan([shop, gallery({})]), 2, "street corner raised mound"],
  [plan([shop, gallery({ door: "" })]), 2, "street"],
  [plan([shop, gallery({ margin: 0.6 })]), 2, "street"],
  [plan([{ ...shop, edge: "open" }, gallery({})]), 2, "part"],
  [plan([shop, gallery({ support: "piers", inset: 0 })]), 3, "street mound"],
  [plan([shop, gallery({ support: "piers", clearance: 3.5 })]), 2, "street"],
  [plan([shop, gallery({ depth: 3 })]), 2, "street"],
  [plan([shop, partial("left", 0.5)]), 2, "street"],
  [plan([shop, partial("centre", 0.4)]), 2, "street corner"],
  [plan([shop, partial("right", 0.1)]), 2, "street"],
  [plan([shop, partial()]), 2, "street"],
  [plan([shop, partial("left", 1)]), 2, "street"],
  [plan([shop, { ...partial("left", 0.5), align: "below" }]), 2, "street"],
  [
    plan([
      { ...stall, spacing: 3.5 },
      { ...gallery({ ...half, margin: 0 }), align: "below" },
    ]),
    2,
    "avenue",
  ],
  [plan([gallery({})]), 2, "avenue"],
  [plan([{ ...shop, spacing: 12 }, partial("left")]), 2, "street"],
  [
    plan([shop, { ...stall, storey: 2 }, { ...gallery({}), storey: 3 }]),
    3,
    "street",
  ],
  // Galleries that differ only in how they are drawn
  [
    plan([
      shop,
      { ...gallery({}), storey: 2 },
      { ...gallery({ surface: "brick" }), storey: 3 },
    ]),
    3,
    "street",
  ],
  // Another row's windows are in the gallery's way.
  [
    plan([
      shop,
      { ...upper, edge: "street", part: "lancet", head: 2, spacing: 5 },
      partial("centre", 0.4),
    ]),
    2,
    "street",
  ],
  [plan([shop, gallery({})], [], jettied), 2, "street"],
  [plan([shop, gallery({ depth: 1.1 })], [], jettied), 2, "street"],
];
const PLACEMENTS: Trial[] = [
  [plan([shop, upper], [], { fittings }), 2, "street splayed corner"],
  [
    plan(
      [row({ edge: "open", surround: "surround", spacing: 2.8 }), upper],
      [
        { at: "bay-boundary", part: "post", edge: "open" },
        { at: "bay-boundary", part: "rod", storey: 1 },
        { at: "bay", part: "sign", offset: [0, 2.3, 0], storey: "upper" },
        { at: "opening", part: "sign", offset: [0, 1.3, 0], storey: 2 },
        { at: "storey", part: "sign", offset: [0.3, 2.5, 0], storey: 2 },
        { at: "edge", part: "sign", offset: [0, 2.5, 0], spacing: 2.5 },
        { at: "edge", part: "sign", offset: [0, 2.5, 0], spacing: 0 },
      ],
    ),
    2,
    "open",
  ],
  // Most of its walls have no openings.
  [plan([row({})], [{ at: "bay-boundary", part: "rod" }]), 1, "open"],
  [
    plan(
      [row({})],
      [
        { at: "eave", part: "sign", spacing: 1.7, offset: [0, 0, -0.9] },
        { at: "eave", part: "sign", edge: "street", offset: [0, -0.4, 0] },
        { at: "ridge", part: "chimney", spacing: 3 },
        { at: "ridge", part: "chimney", offset: [0, 0.6, 0] },
        { at: "roof", part: "chimney", offset: [0.5, 0.1, 1.5], storey: 2 },
        { at: "roof", part: "chimney", offset: [0.5, -2, 1.5] },
        { at: "ground", part: "post", storey: 1 },
        { at: "ground", part: "post", storey: "upper" },
      ],
    ),
    2,
    "open notched bend",
  ],
  [
    plan(
      [],
      [
        { at: "roof", part: "chimney", offset: [4.3, 0, 1.1] },
        { at: "roof", part: "chimney", offset: [-2.4, 0, 0.2] },
        { at: "roof", part: "chimney", offset: [2.1, 0, 1.9] },
      ],
      {
        roof: {
          ...roof,
          family: "hip",
          hipFraction: 0.4,
          pitch: 35,
          overhang: 0.3,
        },
      },
    ),
    1,
    "open notched bend splayed",
  ],
  [plan([], [{ at: "ridge", part: "sign" }], flat), 1, "open"],
  [plan([], [{ at: "ridge", part: "missing" }]), 1, "open"],
  [
    plan([], [{ at: "ridge", part: "chimney", offset: [7.1, 0, 0] }]),
    1,
    "open",
  ],
  [plan([], [{ at: "roof", part: "chimney", offset: [0, 0, 30] }]), 1, "open"],
  [plan([], [{ at: "ground", part: "post", offset: [20, 0, 0] }]), 1, "open"],
  [plan([], [{ at: "storey", part: "sign", offset: [6.9, 0, 0] }]), 1, "open"],
  [plan([], [{ at: "storey", part: "sign", offset: [-6.9, 0, 0] }]), 1, "open"],
  [plan([], [{ at: "storey", part: "sign", offset: [0, 1, 1] }]), 1, "open"],
  [plan([], [{ at: "storey", part: "sign", offset: [0, 2.95, 0] }]), 1, "high"],
  [
    plan(
      [court, shop],
      [
        { at: "storey", part: "sign", edge: "court", offset: [0, 2.3, 0] },
        { at: "opening", part: "sign", offset: [0, 2.45, 0], edge: "street" },
        { at: "shop", part: "sign", offset: [0, 2.45, 0], storey: 1 },
        { at: "opening", part: "rod", offset: [0, 0, -0.1], edge: "court" },
      ],
      { states: { fire: [{ at: "bay", part: "sign", offset: [0, 2.4, 0] }] } },
    ),
    1,
    "court corner mid",
  ],
  // The street has only a part of the wall.
  [
    plan(
      [{ ...shop, edge: "open" }],
      [
        { at: "opening", part: "sign", offset: [0, 2.45, 0], edge: "street" },
        { at: "bay", part: "sign", offset: [0, 2.4, 0], edge: "street" },
      ],
    ),
    1,
    "part",
  ],
  [
    plan(
      [shop, { ...upper, edge: "street" }],
      [{ at: "bay", part: "sign", offset: [0, 2.4, 0], edge: "street" }],
      jettied,
    ),
    2,
    "street",
  ],
  [
    plan(
      [shop],
      [{ at: "storey", part: "sign", offset: [0, 0, 0.3], storey: 2 }],
      jettied,
    ),
    2,
    "street",
  ],
  [
    plan(
      [row({ edge: "open" })],
      [
        { at: "bay-boundary", part: "post" },
        { at: "bay", part: "chimney" },
        { at: "storey", part: "sign", offset: [0, 2, -0.9] },
      ],
      {
        layout: "hall",
        bays: { axis: "long", spacing: 3, maximum: 4, aisle: 0.2 },
      },
    ),
    1,
    "open",
  ],
  [
    plan(
      [shop, row({ edge: "open", sill: 1.1 }), upper],
      [
        { at: "roof", part: "chimney", offset: [0, 0, 0.5] },
        { at: "opening", part: "rod" },
      ],
      { ...divided({ minimumDepth: 6, front: [3, 5] }), fittings },
    ),
    2,
    "street",
  ],
];

/** Lots with doors, shops and neighbours on a ring's edges, by name */
export function furnished(drawn: Rings) {
  // At an angle, a long way from the origin
  const [x, y] = unit([3, 1]);
  const turned = (ring: Point[]) =>
    ring.map(([a, b]): Point => [700 + x * a - y * b, y * a + x * b - 90]);
  const sides: Point[] = [
    [14, 0],
    [14, 9],
    [0, 9],
  ];
  const rings: Rings = {
    ...drawn,
    wide: turned([[0, 0], ...sides]),
    beaded: turned([[0, 0], [5, 0], ...sides]),
  };
  // Part of an edge, from one share of its length to another
  const on = (ring: Point[], i: number, from = 0, to = 1) => {
    const total = length(edge(ring, i));
    return { edge: i, start: from * total, end: to * total };
  };
  const along = (ring: Point[], i: number, share: number) =>
    move(at(ring, i), edge(ring, i), share);
  const road = { segment: "road", side: "left", piece: 0 } as const;
  const street = (ring: Point[], i: number, from = 0, to = 1) => ({
    ...on(ring, i, from, to),
    ...road,
    margins: [0, 5] as Point,
  });
  const stop = { segment: "road", side: "left", offset: 1 } as const;
  const door = (street: number, distance: number) => ({
    stop,
    match: { street, distance },
  });
  const rights = (ring: Point[], distance = 1.5, above = 0, ground?: number) =>
    ring.map((_, i) => ({
      ...on(ring, i),
      distance: [distance, distance] as Point,
      above,
      ground,
    }));
  // The first has an empty name, and two have the same one.
  const establishments = [
    { id: "b", kind: "smith" },
    { id: "a", kind: "baker" },
    { id: "", kind: "baker" },
    { id: "c", kind: "baker", frontage: { edge: 0, bay: 2 } },
    { id: "b", kind: "baker" },
  ];
  const { wide = [], beaded = [], bend = [], splayed = [] } = rings;
  const { notched = [], clockwise = [] } = rings;
  const shops = (ring: Point[]): Partial<Site> => ({
    ring,
    streets: [street(ring, 0)],
    entrances: [door(0, 1.7)],
    projections: rights(ring),
    establishments,
  });
  const front = (from: number, to: number, ...entrances: Entrance[]) => ({
    streets: [street(wide, 0, from, to)],
    entrances,
    projections: rights(wide),
  });
  const yard = { projections: rights(wide), courtFaces: [on(wide, 1)] };
  const known: Record<string, Partial<Site>> = {
    open: { floor: 0.4, projections: rights(wide) },
    street: shops(wide),
    bend: { ring: bend, projections: rights(bend) },
    splayed: shops(splayed),
    notched: { ring: notched, projections: rights(notched, 0.9) },
    clockwise: {
      ring: clockwise,
      projections: rights(clockwise),
      vacant: true,
    },
    corner: {
      floor: 0.4,
      streets: [street(wide, 0), street(wide, 1, 0.1, 0.9)],
      entrances: [door(1, 3), door(0, 9)],
      projections: rights(wide, 1),
      fire: true,
      establishments: [
        { id: "c", kind: "baker", frontage: { edge: 1, bay: 0 } },
        ...establishments.slice(0, 2),
      ],
    },
    // Doors close to one another, but round a corner
    beside: {
      streets: [street(wide, 0), street(wide, 1)],
      entrances: [door(1, 3), door(0, 3.2)],
      projections: rights(wide),
    },
    raised: { ...shops(wide), projections: rights(wide, 1.5, 2.9) },
    high: { projections: rights(wide, 1.5, 2.9) },
    mound: { ...shops(wide), projections: rights(wide, 1.5, 0, 0.7) },
    joined: {
      floor: 0.4,
      shared: [{ ...on(wide, 2, 0.1, 0.8), top: 2.5 }, on(wide, 3, 0.5, 1)],
      projections: rights(wide),
    },
    // Entrances
    crowded: front(0, 1, door(0, 5), door(0, 6.1)),
    pair: front(0, 1, door(0, 9), door(0, 3)),
    unmatched: front(0, 1, { stop }),
    avenue: front(0, 1),
    past: front(0, 0.5, door(0, 9)),
    fringe: front(0, 1, door(0, 0.3)),
    part: front(0.3, 0.7, door(0, 5.5)),
    beaded: {
      ring: beaded,
      streets: [street(beaded, 1)],
      entrances: [door(0, 0)],
      projections: rights(beaded),
    },
    // Doors onto a court
    yard,
    mid: { ...yard, courtDoor: along(wide, 1, 0.4) },
    end: { ...yard, courtDoor: along(wide, 1, 0.05) },
    tight: { ...yard, courtDoor: along(wide, 1, 0.15) },
    off: { ...yard, courtDoor: move(along(wide, 1, 0.4), edge(wide, 0), -0.1) },
    beyond: {
      courtFaces: [on(wide, 1, 0, 0.4)],
      courtDoor: along(wide, 1, 0.8),
    },
    court: {
      ...front(0, 1, door(0, 7)),
      courtFaces: [on(wide, 1), { ...on(wide, 2, 0.3, 1), doorOnly: true }],
      courtDoor: along(wide, 1, 0.5),
      fire: true,
    },
  };
  return Object.entries(known).map(([id, fields], i): Site => ({
    id,
    kind: "house",
    seed: word(i, "opening"),
    ring: wide,
    floor: 0,
    height: 8,
    roof: "tile",
    wall: "brick",
    ...fields,
  }));
}

/**
 * What plans put on walls and roofs. `packaged` are the plans of packages, and `alone` leaves out
 * the ones made here.
 */
export function openings(rings: Rings, packaged: Packaged[], alone: boolean) {
  const sites = furnished(rings);
  const own = [...ROWS, ...GALLERIES, ...PLACEMENTS].map(
    ([rule, storeys, names, parts = []]) => ({
      parts: PARTS,
      rule,
      storeys,
      names,
      swaps: () => ({ parts, surfaces: [] }),
    }),
  );
  const names = alone
    ? "open street bend splayed notched clockwise corner part court"
    : "open street";
  const plans = [
    ...(alone ? [] : own),
    ...packaged.map((p) => ({ ...p, storeys: p.rule.storeys.length, names })),
  ];
  const known = [...new Set(plans.map((p) => p.parts))];
  const cases = plans.flatMap(({ parts, rule, storeys, names, swaps }, plan) =>
    names.split(" ").flatMap((name) => {
      const lot = sites.findIndex((site) => site.id === name);
      const site = at(sites, lot);
      const f = orient(site);
      const { result: ranges } = attempt(() =>
        planRanges(f, rule, storeys, true),
      );
      if (!ranges) return [];
      const catalogue = { parts } as Catalogue;
      const maps = swaps(site);
      const planned = attempt(() =>
        planOpenings(catalogue, site, rule, ranges, maps),
      );
      const { openings, galleries } = planned.result ?? {};
      const attached =
        openings &&
        attempt(() => planParts(catalogue, f, rule, ranges, openings, maps));
      return [
        {
          plan,
          lot,
          storeys,
          swaps: maps.parts,
          openings: galleries
            ? {
                result: [
                  openings?.map((o) => opening(o, rule)),
                  galleries.map((g) => [
                    location(g),
                    // The first row that has a gallery like it
                    rule.rows?.findIndex((r) =>
                      isDeepStrictEqual(r.gallery, g.spec),
                    ),
                    g.bays,
                    g.runs.map((r) => [r.start, r.end, r.out]),
                  ]),
                ],
              }
            : planned,
          parts: attached?.result
            ? {
                result: attached.result.map((a) =>
                  attachment(a, openings ?? []),
                ),
              }
            : attached,
        },
      ];
    }),
  );
  return {
    parts: known,
    plans: plans.map(({ parts, rule }) => ({
      parts: known.indexOf(parts),
      rule,
    })),
    lots: sites,
    cases,
  };
}
