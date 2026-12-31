/**
 * What `record.ts` records of the drawings. A list stands for the fields of a Rust type, in their
 * order.
 */
import { drawParts } from "./draw-parts";
import { type Batch, Builder, type Drawing } from "./drawing";
import { orient } from "./footprint";
import { at } from "./geometry";
import { planOpenings } from "./openings";
import { type Attachment, planParts } from "./parts";
import { planRanges } from "./ranges";
import {
  attempt,
  divided,
  ranged,
  type Rings,
  roof,
} from "./record-footprints";
import {
  furnished,
  gallery,
  type Packaged,
  part,
  partial,
  PARTS,
  plan,
  row,
  shop,
  upper,
} from "./record-openings";
import { drawShell } from "./shell";
import type {
  Catalogue,
  Detail,
  Mesh,
  Part,
  Placement,
  Point,
  Reduction,
  Roof,
  Row,
  Rule,
  Site,
  Sprite,
  Storey,
} from "./types";

function batch(b: Batch) {
  // The Rust leaves the sky's visibility out.
  if (
    b.skyVis.length !== b.position.length / 3 ||
    b.skyVis.some((v) => v !== 1)
  )
    throw new Error("Part of the sky is hidden");
  return [
    b.surface,
    b.position,
    b.normal,
    b.uv,
    b.tint,
    b.band ?? [],
    b.opening ?? [],
    b.lining ?? [],
    b.indices,
    b.features.map((f) => [f.key, f.start, f.count]),
  ];
}
function drawing(d: Drawing, parts: Attachment[]) {
  // Every part with the same name is a mesh if one is, so they are in the same order.
  let place = -1;
  const next = ({ id }: Attachment) => {
    place = parts.findIndex((p, i) => i > place && p.id === id);
    return place;
  };
  return [
    d.origin,
    d.batches.map(batch),
    d.instances.map((i) => [
      i.key,
      next(i.part),
      i.part.position,
      [
        i.mesh.path,
        i.mesh.triangles,
        Object.entries(i.mesh.bindings),
        i.mesh.colourScale,
        i.mesh.attributes,
      ],
      i.reveal && [i.reveal.depth, i.reveal.lining],
    ]),
    d.triangles,
    d.materials,
  ];
}

const bits = new DataView(new ArrayBuffer(8));
/** A hash of a list as it would be written. The tests work it out in the same way. */
function digest(list: unknown[]) {
  let hash = 0xcbf29ce484222325n;
  const add = (n: number) => {
    bits.setFloat64(0, n);
    hash = BigInt.asUintN(64, (hash ^ bits.getBigUint64(0)) * 0x100000001b3n);
    hash ^= hash >> 32n;
  };
  const visit = (value: unknown) => {
    if (typeof value === "number" && Number.isFinite(value)) add(value);
    else if (Array.isArray(value)) {
      add(value.length);
      value.forEach(visit);
    } else if (value === undefined || value === null) add(-1);
    else {
      const text = new TextEncoder().encode(String(value));
      add(text.length);
      text.forEach(add);
    }
  };
  visit(list);
  return hash.toString(16);
}

const image = { width: 256, height: 512 };
const region = (
  [x, y, w, h]: [number, number, number, number],
  repeat?: [number, number],
) => ({
  origin: [x, y] as [number, number],
  size: [w, h] as [number, number],
  repeat,
});
const SURFACES = {
  brick: { repeat: [2, 3] },
  // Nothing says how large the images of stone are.
  stone: {},
  oak: {
    repeat: [1.5, 0.5],
    baseColour: image,
    regions: { face: region([16, 32, 64, 96]) },
  },
  tile: {
    repeat: [3, 2.5],
    baseColour: image,
    regions: {
      course: region([0, 64, 256, 32], [5, 1.2]),
      ridge: region([0, 128, 256, 64]),
      whole: region([0, 0, 256, 512], [0, 1]),
    },
  },
  board: { repeat: [0.7, 0.3] },
  lining: { repeat: [1.1, 0.9] },
  slate: {
    repeat: [2, 1],
    baseColour: { width: 128, height: 128 },
    regions: {
      course: region([32, 0, 64, 16], [2.5, 0.8]),
      face: region([0, 64, 32, 64]),
    },
  },
  blank: { regions: { face: region([0, 0, 8, 8]) } },
} as unknown as Catalogue["materials"]["surfaces"];

const mesh = (bindings: Mesh["bindings"], triangles = 24): Mesh => ({
  path: `${Object.keys(bindings).join("-")}.glb`,
  triangles,
  bindings,
  colourScale: 1.37,
  attributes: ["lining", "skyVis", "band", "opening"],
});
const sprite = (
  size: Sprite["size"],
  pivot: Sprite["pivot"],
  surface = "oak",
  region = "face",
): Sprite => ({ surface, region, size, pivot });
const { window, casement, door, sign, chimney, lancet } = PARTS as Record<
  "window" | "casement" | "door" | "sign" | "chimney" | "lancet",
  Part
>;
const panel = sprite([0.9, 1.1], [0.45, 0.1]);
/** The parts of the openings' recordings, with other drawings */
const DRAWN: Record<string, Part> = {
  ...PARTS,
  window: {
    ...window,
    near: mesh({ pane: "glass", frame: "oak" }),
    middle: panel,
  },
  lancet: { ...lancet, near: panel, middle: sprite([0.6, 1], [0.3, 0]) },
  casement: { ...casement, near: panel, middle: mesh({ frame: "oak" }, 6) },
  // Its materials have the same surface where oak replaces the boards.
  door: { ...door, near: mesh({ leaf: "oak", frame: "board" }), middle: panel },
  sign: {
    ...sign,
    near: mesh({ board: "board" }),
    middle: mesh({ board: "stone" }, 4),
  },
  chimney: {
    ...chimney,
    near: mesh({ stack: "stone", pot: "tile" }),
    middle: panel,
  },
  hollow: { ...window, near: mesh({}), middle: panel },
  flue: { ...chimney, near: mesh({}), middle: panel },
  torn: {
    ...window,
    near: sprite([1, 1], [0, 0], "oak", "back"),
    middle: panel,
  },
  plain: { ...window, near: sprite([1, 1], [0, 0], "blank"), middle: panel },
  lost: { ...window, near: sprite([1, 1], [0, 0], "nothing"), middle: panel },
  rod: part([0.2, 2.5, 0.2], [], PARTS.rod?.clearance),
};

const frame: Storey = {
  height: 2.6,
  support: "frame",
  surface: "oak",
  repeat: true,
};
const pattern = { surface: "frame", base: 0.25, cells: [0, 2, 1, 3, 3] };
const jetty = {
  edge: "street",
  mode: "perpendicular",
  distance: 0.5,
} as const;
const brick: Storey = { height: 3, support: "wall", surface: "brick" };
const reveal: NonNullable<Row["reveal"]> = {
  depth: 0.15,
  lining: [0.8, 0.6, 0.4],
  backing: "separate",
  panes: false,
};
const gable: Roof = { ...roof, family: "gable", pitch: 35 };
/** A roof with every kind of edge */
const boarded: Partial<Roof> = {
  overhang: 0.4,
  thickness: 0.12,
  soffit: "lining",
  edge: { surface: "board", drop: 0.07 },
};
const roofed = (fields: Partial<Roof>, rest: Partial<Rule> = {}) =>
  plan([], [], { roof: { ...gable, ...fields }, ...rest });
const windows = (fields: Partial<Row>, rest: Partial<Rule> = {}) =>
  plan([row({ edge: "open", ...fields })], [], rest);
const chimneys = (part: string): Placement[] => [
  { at: "ridge", part, offset: [0, 0, 0.4] },
];

interface Trial {
  rule: Rule;
  storeys?: number;
  /** Names of the lots to draw it on, which is the open one if this is absent */
  lots?: string;
  /** Whether to record the first drawing in full */
  whole?: boolean;
  /** Each is a detail and then the reductions. It is drawn near, with none, if this is absent. */
  levels?: string;
  /** Replacements for surfaces */
  swaps?: Record<string, string>[];
}
const EVERY = "middle+facets+reveals+bands+flat-parts";

const WALLS: Trial[] = [
  { rule: roofed({}), whole: true, lots: "slope hill notched" },
  { rule: roofed({}), lots: "short" },
  { rule: roofed({}), lots: "bare" },
  // Storeys that project over a street, and the same with no street
  {
    rule: plan([shop], [], {
      storeys: [brick, { ...brick, jetty, repeat: true }],
    }),
    storeys: 3,
    lots: "street clockwise",
  },
  // The ground floor can't project, whatever the plan says.
  { rule: roofed({}, { storeys: [{ ...brick, jetty }] }), lots: "clockwise" },
  // Posts, with foundations
  {
    rule: roofed({}, { storeys: [{ ...brick, support: "posts" }] }),
    lots: "slope",
  },
  // Timbers
  {
    rule: windows(
      { edge: "principal", spacing: 5 },
      { storeys: [{ ...frame, pattern }] },
    ),
    levels: "near near+bands",
    lots: "slope joined",
    whole: true,
  },
  {
    rule: windows(
      { spacing: 0.9, pier: 0.1 },
      { storeys: [{ ...frame, pattern }] },
    ),
    levels: "near near+bands",
  },
  {
    rule: windows({}, { storeys: [frame] }),
    lots: "joined",
    levels: "near middle+bands",
  },
  // A pattern in the surface that the storey below has
  {
    rule: windows(
      { storey: 2 },
      {
        storeys: [
          { ...frame, repeat: false },
          { ...brick, pattern: { ...pattern, surface: "oak" } },
        ],
      },
    ),
    storeys: 2,
    levels: "near+bands middle",
  },
  {
    rule: roofed(
      {},
      { storeys: [{ ...frame, pattern: { ...pattern, cells: [] } }] },
    ),
  },
  // The roof of a lower range against a wall
  {
    rule: {
      ...roofed({}, divided({ minimumDepth: 6, front: [3, 5] })),
      storeys: [{ ...brick, repeat: true }],
      roof: gable,
    },
    storeys: 2,
    lots: "open slope",
  },
  { rule: { ...roofed({}), layout: "ranges" }, lots: "notched bend" },
  // A gable against a wall, which starts below the floor or the head of the wall and ends above it
  ...[1, 2].map((storeys): Trial => {
    const { layout, ranges } = divided({ minimumDepth: 6, front: [3, 5] });
    const rearRoof: Roof = { ...gable, ridge: "short", pitch: 20 };
    return {
      rule: {
        ...windows({}, { storeys: [{ ...brick, repeat: true }] }),
        layout,
        ranges: { ...ranges, rearStoreys: 1, rearHeight: 2.4, rearRoof },
        roof: gable,
      },
      storeys,
    };
  }),
  {
    rule: {
      ...ranged,
      storeys: [{ ...frame, pattern }],
      roof: { ...gable, ridge: "front" },
      ranges: {
        rearStoreys: 1,
        rearRoof: { ...roof, family: "lean-to", ridge: "front", pitch: 15 },
      },
    },
    storeys: 2,
    levels: "near near+bands",
    lots: "bend notched",
  },
];
const ARCHES: Trial[] = (["round", "segmental", "pointed", "flat"] as const)
  .map((shape): Trial => ({
    rule: windows({
      edge: "principal",
      spacing: 9,
      shape,
      part: "lancet",
      reveal,
      head: 2,
    }),
    levels: "near+facets near middle+reveals middle+facets+reveals",
    whole: shape === "round",
  }))
  .concat([
    // Too low for the whole of its arch
    {
      rule: windows({
        shape: "round",
        sill: 1.7,
        minimumWidth: 1.6,
        spacing: 3,
      }),
      levels: "near middle+facets",
    },
    // Openings whose sides are a fraction of a micrometre from those of the row below
    {
      rule: plan([row({}), row({ sill: 2.3, head: 2.8, pier: 0.3000001 })]),
    },
    // Rows above one another, the highest first
    {
      rule: plan([
        row({ sill: 2.2, head: 2.8, spacing: 1.7 }),
        row({ sill: 1, head: 2, shape: "segmental" }),
        row({ sill: 0, head: 0.9, spacing: 1.3 }),
      ]),
    },
  ]);
const ROOFS: Trial[] = [
  { rule: roofed({ ...boarded }), lots: "open bend leaning", whole: true },
  { rule: roofed({ ...boarded, ridge: "front" }), lots: "open leaning" },
  { rule: roofed({ ...boarded, soffit: "" }) },
  { rule: roofed({ ...boarded, soffit: undefined }) },
  {
    rule: roofed({ ...boarded, edge: { surface: "board", at: "gable" } }),
    lots: "open bend leaning",
  },
  {
    rule: roofed({
      ...boarded,
      edge: { surface: "board", at: "eave", drop: 0.2 },
    }),
    lots: "open leaning",
  },
  { rule: roofed({ thickness: 0.1, overhang: 0.3 }) },
  { rule: roofed({ ...boarded, thickness: 0 }) },
  {
    rule: roofed({ ...boarded, family: "hip", hipFraction: 0.4 }),
    lots: "open bend leaning skewed",
  },
  { rule: roofed({ ...boarded, family: "flat" }), lots: "open bend" },
  {
    rule: roofed({ ...boarded, family: "lean-to", ridge: "front", pitch: 12 }),
    lots: "open leaning",
  },
  {
    rule: roofed({
      ...boarded,
      family: "inward",
      opening: [0.3, 0.4],
      pitch: 20,
    }),
  },
  // Courses
  {
    rule: roofed({ band: "course" }),
    levels: "near near+bands",
    lots: "open bend leaning",
  },
  {
    rule: roofed({ band: "ridge" }),
    levels: "near+bands near",
    whole: true,
  },
  {
    rule: roofed({ band: "course", family: "flat" }),
    levels: "near near+bands",
  },
  { rule: roofed({ band: "whole" }) },
  { rule: roofed({ band: "" }) },
  { rule: roofed({ band: "hip" }) },
  // Every name that a drawing takes a surface from
  {
    rule: roofed({ ...boarded, band: "course" }),
    swaps: [
      { tile: "oak", board: "brick", lining: "board" },
      { oak: "slate", brick: "lining" },
    ],
  },
];
const FITTINGS: Trial[] = [
  // Reveals of each kind, one of them with a surround
  ...(["window", "casement", "door"] as const).flatMap((part): Trial[] =>
    [
      { ...reveal, backing: "face" as const },
      { ...reveal, panes: true, depth: 0.2 },
      { ...reveal, depth: 0 },
    ].map((reveal, i) => ({
      rule: windows({
        edge: "principal",
        spacing: part === "window" ? 2.2 : 5,
        part,
        reveal,
        head: part === "door" ? 2.4 : 2.2,
        sill: part === "door" ? 0 : 1,
        surround: i === 1 && part === "window" ? "surround" : undefined,
      }),
      levels: `near+reveals near middle middle+reveals+facets ${EVERY}`,
      whole: i === 1 && part === "casement",
    })),
  ),
  {
    rule: plan(
      [row({ part: "window" })],
      [
        ...chimneys("chimney"),
        { at: "roof", part: "chimney", offset: [2, 0, 0.8] },
        // Higher than where it meets the roof
        { at: "roof", part: "chimney", offset: [-3, 0.49, 0] },
        { at: "storey", part: "sign", offset: [0.3, 2.5, 0] },
        { at: "opening", part: "sign", offset: [0, 1.3, 0] },
        { at: "opening", part: "rod" },
        { at: "edge", part: "lancet", offset: [0, 0.1, 0.02], edge: "open" },
        { at: "bay-boundary", part: "post", edge: "open" },
      ],
    ),
    levels: `near middle near+flat-parts ${EVERY}`,
    lots: "open notched",
  },
  {
    rule: plan(
      [],
      [
        ...chimneys("chimney"),
        { at: "edge", part: "lancet", offset: [0, 0.1, 0.02] },
      ],
    ),
    whole: true,
  },
  { rule: plan([], chimneys("flue")) },
  {
    rule: windows({ part: "hollow", reveal }),
    levels: "near near+reveals",
  },
  {
    rule: windows({ part: "hollow", reveal: { ...reveal, depth: 0 } }),
  },
  { rule: windows({ part: "torn" }) },
  { rule: windows({ part: "plain" }) },
  { rule: windows({ part: "lost" }) },
  // One surface for everything, once its replacements have applied
  {
    rule: windows({ part: "door", sill: 0, head: 2.4, reveal }),
    levels: "near middle middle+reveals",
    swaps: [{ board: "oak", brick: "oak", tile: "oak" }],
  },
  {
    rule: windows({ part: "lancet" }),
    swaps: [{ oak: "slate" }],
  },
];
const GALLERIES: Trial[] = [
  { rule: plan([shop, gallery({})]), storeys: 2, lots: "street" },
  {
    rule: plan([shop, gallery({ support: "piers", inset: 0 })]),
    storeys: 3,
    lots: "street",
  },
  {
    rule: plan([shop, partial("left", 0.5)]),
    storeys: 2,
    lots: "street corner",
  },
  {
    rule: plan([shop, partial("centre", 0.4)]),
    storeys: 2,
    lots: "street",
    levels: `near ${EVERY}`,
  },
  { rule: plan([shop, partial("right", 1)]), storeys: 2, lots: "street" },
  {
    rule: plan(
      [
        shop,
        { ...upper, edge: "street", storey: 3 },
        { ...partial("centre", 0.4), storey: 2 },
      ],
      [],
      {
        storeys: [brick, { ...frame, pattern, jetty }],
      },
    ),
    storeys: 3,
    lots: "street",
    levels: "near near+bands",
  },
];

/** Lots for the drawings, by name */
function lots(rings: Rings): Site[] {
  const found = furnished(rings);
  const open = found.find((lot) => lot.id === "open") as Site;
  const { skewed = [], splayed = [] } = rings;
  const alone = (id: string, ring: Point[]) => {
    const wide = { start: 0, end: 99, distance: [1, 1] as Point, above: 0 };
    const projections = ring.map((_, edge) => ({ ...wide, edge }));
    return { ...open, id, ring, projections };
  };
  const slope = { ...open, terrain: [0, 0.1, 0.4, 0.3] };
  return [
    ...found,
    { ...slope, id: "slope" },
    // Fewer heights than corners
    { ...slope, id: "short", terrain: [0, 0.2, 0.1] },
    { ...slope, id: "bare", terrain: [] },
    // Level with the floor, and above it
    { ...slope, id: "hill", terrain: [0.4, 0.4, 0.4, 1] },
    alone("skewed", skewed),
    alone("leaning", splayed),
  ];
}

/** A level as it is written: a detail and then the reductions, with `+` between them */
function level(text: string) {
  const [detail, ...reductions] = text.split("+");
  return [detail as Detail, reductions as Reduction[]] as const;
}

/**
 * The drawings of plans. `packaged` are the plans of packages, and `alone` leaves out the ones made
 * here.
 */
export function drawings(rings: Rings, packaged: Packaged[], alone: boolean) {
  const sites = lots(rings);
  const trials = [...WALLS, ...ARCHES, ...ROOFS, ...FITTINGS, ...GALLERIES];
  const own = trials.map(
    ({ storeys = 1, lots = "open", levels = "near", swaps = [], ...rest }) => ({
      parts: DRAWN,
      surfaces: SURFACES,
      storeys,
      lots,
      levels: levels.split(" "),
      swaps: () => ({ parts: [], surfaces: swaps }),
      whole: false,
      ...rest,
    }),
  );
  const names = alone
    ? "street slope hill joined splayed notched corner court"
    : "open street";
  const plans = [
    ...(alone ? [] : own),
    ...packaged.map((p) => {
      const { reductions = [], storeys } = p.rule;
      // Those that a building can be drawn with, one after another
      const steps = [0, ...reductions.map((_, i) => i + 1)].map((n) =>
        reductions.slice(0, n),
      );
      const levels = ["near", "middle"].flatMap((detail) =>
        steps.map((step) => [detail, ...step].join("+")),
      );
      return {
        ...p,
        storeys: storeys.length,
        lots: names,
        levels,
        whole: false,
      };
    }),
  ];
  const known = [...new Set(plans.map((p) => p.parts))];
  const sheets = [...new Set(plans.map((p) => p.surfaces))];
  const faults: string[] = [];
  const cases = plans.flatMap((p, i) =>
    p.lots.split(" ").flatMap((name, j) => {
      const lot = sites.findIndex((site) => site.id === name);
      const site = at(sites, lot);
      const { parts, rule, storeys } = p;
      const catalogue = {
        parts,
        materials: { surfaces: p.surfaces },
      } as unknown as Catalogue;
      const maps = p.swaps(site);
      const f = orient(site);
      const planned = attempt(() => {
        const ranges = planRanges(f, rule, storeys, true);
        const found = planOpenings(catalogue, site, rule, ranges, maps);
        const { openings } = found;
        const attached = planParts(catalogue, f, rule, ranges, openings, maps);
        return { ranges, ...found, attached };
      });
      if (!planned.result) {
        // What fits is up to a package, but each plan here is for its drawings.
        if (i < plans.length - packaged.length)
          faults.push(`Plan ${i} on ${name}: ${planned.error}`);
        return [];
      }
      const { ranges, openings, galleries, attached } = planned.result;
      const drawings = p.levels.map((text, k) => {
        const [detail, reductions] = level(text);
        const drawn = attempt(() => {
          const b = new Builder(site, catalogue, reductions, maps.surfaces);
          drawShell(b, ranges, openings, galleries);
          drawParts(b, attached, detail);
          return b.finish();
        });
        if (!drawn.result) return { level: text, ...drawn };
        const list = drawing(drawn.result, attached);
        const result = p.whole && !j && !k ? list : digest(list);
        return { level: text, result };
      });
      return [{ plan: i, lot, storeys, swaps: maps, drawings }];
    }),
  );
  if (faults.length) throw new Error(faults.join("\n"));
  const used = [...new Set(cases.map((c) => c.lot))];
  return {
    parts: known,
    surfaces: sheets,
    plans: plans.map(({ parts, surfaces, rule }) => ({
      parts: known.indexOf(parts),
      surfaces: sheets.indexOf(surfaces),
      rule,
    })),
    lots: used.map((lot) => sites[lot]),
    cases: cases.map((c) => ({ ...c, lot: used.indexOf(c.lot) })),
  };
}
