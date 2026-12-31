/**
 * What `record.ts` records of whole buildings. A list stands for the fields of a Rust type, in
 * their order.
 */
import type { Drawing } from "./drawing";
import { at, word } from "./geometry";
import {
  type Building,
  type Diagnostic,
  type Factors,
  generateBuilding,
} from "./index";
import { orient } from "./footprint";
import { resolveRows } from "./library";
import { planRanges } from "./ranges";
import { DRAWN, drawing, SURFACES } from "./record-drawings";
import { digest } from "./record-json";
import { attempt, box, type Rings } from "./record-footprints";
import {
  attachment,
  balcony,
  furnished,
  gallery,
  opening,
  plan,
  row,
  shop,
} from "./record-openings";
import { range } from "./record-ranges";
import type {
  Catalogue,
  GradedRule,
  Point,
  Row,
  Rule,
  Site,
  Storey,
} from "./types";

/** A package with the sites of a town, or without any */
export interface Settled {
  catalogue: Catalogue;
  town?: { sites: Site[]; finishes?: Factors };
}
interface Case {
  /** The place of a site, and the fields that replace its own */
  lot: number;
  site: Partial<Site>;
  factors?: Factors;
  /** Whether to record the plan and the drawings in full */
  whole?: boolean;
}

const diagnostic = (d: Diagnostic) => [
  d.owner,
  d.kind,
  d.seed,
  d.reason,
  d.rule,
  d.grade,
  d.finish,
  d.storeys,
  d.feature,
  d.counts &&
    [d.counts.near, d.counts.middle].map((c) => [c.triangles, c.materials]),
];

/** The rows of the plan that a building was drawn from */
function rule(catalogue: Catalogue, b: Building): Rule | undefined {
  if (!b.plan) return undefined;
  const rules = resolveRows(catalogue)[b.site.kind] ?? [];
  const found = at(rules, b.plan.ruleIndex);
  return "grades" in found ? at(found.grades, b.plan.grade ?? 0).plan : found;
}

function building(catalogue: Catalogue, b: Building, whole?: boolean) {
  const { mode, plan, near, middle, diagnostics } = b;
  const chosen = rule(catalogue, b);
  const written = (list: unknown[]) => (whole ? list : digest(list));
  const drawn = (d?: Drawing) => d && written([d.reductions, ...drawing(d)]);
  return [
    mode,
    diagnostics.map(diagnostic),
    plan && [
      plan.ruleIndex,
      plan.grade,
      plan.finish,
      plan.count,
      Number("courtDoorOmitted" in plan),
    ],
    plan &&
      chosen &&
      written([
        plan.ranges.map((r) => range(r, true)),
        plan.openings.map((o) => opening(o, chosen)),
        plan.galleries.map((g) => balcony(g, chosen)),
        plan.parts.map((a) => attachment(a, plan.openings)),
      ]),
    drawn(near),
    drawn(middle),
  ];
}

const storey: Storey = {
  height: [2, 4],
  support: "wall",
  surface: "brick",
  repeat: true,
};
const flat = { family: "flat", surface: "tile" } as const;
/** A plan with a flat roof, so that its height is that of its storeys */
const bare = (rest: Partial<Rule> = {}, rows: Row[] = []) =>
  plan(rows, [], { storeys: [storey], roof: flat, ...rest });
const jetty = {
  edge: "principal",
  mode: "perpendicular",
  distance: 0.5,
} as const;
/** No drawing fits, so every number of storeys is tried. */
const costly = { limits: { near: 1 } };
const reveal = {
  depth: 0.15,
  lining: [0.8, 0.6, 0.4],
  backing: "separate",
  panes: false,
} satisfies Row["reveal"];
const arched = row({ shape: "round", part: "lancet", reveal, head: 2 });
const yard = row({ edge: "court", sill: 0, head: 2, part: "oak" });

/** A kind of building for each thing that the generator decides */
const KINDS: Catalogue["buildings"] = {
  // Storeys
  any: [bare()],
  listed: [bare(costly)],
  exact: [bare({ storeys: [{ ...storey, height: 3 }] })],
  limited: [bare({ ...costly, when: { storeys: [2, 3] } })],
  fixed: [
    bare({
      ...costly,
      storeys: [
        { ...storey, repeat: false },
        { ...storey, repeat: false },
      ],
    }),
  ],
  pitched: [
    bare({
      ...costly,
      roof: {
        family: "gable",
        ridge: "long",
        pitch: [40, 50],
        surface: "tile",
      },
    }),
  ],
  // Each jetty makes the roof wider, and in the end it is too high.
  leaning: [
    bare({
      ...costly,
      storeys: [storey, { ...storey, jetty }],
      roof: {
        family: "gable",
        ridge: "long",
        pitch: [40, 50],
        maximumRise: 4.2,
        surface: "tile",
      },
    }),
  ],
  // No number of storeys has a usual height.
  steep: [
    bare({
      roof: {
        family: "gable",
        pitch: [40, 50],
        maximumRise: 1,
        surface: "tile",
      },
    }),
  ],
  hollow: [bare({ storeys: [] })],
  // Grades
  graded: [
    {
      when: { wall: ["brick"] },
      grades: [
        { weight: 1, plan: bare() },
        {
          weight: 30,
          // Only the rule's own conditions count.
          plan: bare({ when: { wall: ["mud"], storeys: [5, 5] } }, [row({})]),
        },
      ],
      weights: { rich: [1, 40], "": [40, 1], poor: [1, 1, 40], none: [] },
    },
  ],
  ungraded: [{ grades: [], weights: { poor: [1] } }],
  // Finishes
  finished: [
    bare({
      finishes: [
        { finish: "limed", wall: ["brick"] },
        { finish: "dark", weight: 2, weights: { "": 16 } },
      ],
      states: { derelict: { lining: "stone", tile: "stone" } },
    }),
  ],
  unsuited: [bare({ finishes: [{ finish: "dark", wall: ["mud"] }] })],
  misnamed: [bare({ finishes: [{ finish: "mauve" }] })],
  // Budgets
  second: [bare({ when: { wall: ["mud"] } }), bare(costly), bare()],
  middle: [
    bare({ limits: { middle: 1 } }, [row({})]),
    bare({ limits: { near: 100 } }, [row({})]),
    bare(),
  ],
  // Its last features differ near and at middle distance.
  both: [
    bare({ limits: { near: 1, middle: 1 } }, [
      row({}),
      row({ part: "lancet", storey: "upper" }),
    ]),
  ],
  half: [
    bare({ limits: { middle: 1 } }, [
      row({}),
      row({ part: "lancet", storey: "upper" }),
    ]),
  ],
  // Its drawings are as large as they can be.
  exactly: [bare({ limits: { near: 10, middle: 10, materials: 2 } })],
  drab: [bare({ limits: { materials: 1 } })],
  large: [bare({}, [row({ spacing: 0.7, pier: 0.05 })])],
  reduced: [
    bare(
      {
        reductions: ["facets", "reveals", "flat-parts"],
        limits: { near: 150, middle: 160 },
      },
      [arched],
    ),
  ],
  repeated: [
    bare(
      {
        reductions: ["facets", "facets", "reveals", "facets", "flat-parts"],
        limits: { near: 150, middle: 160 },
      },
      [arched],
    ),
  ],
  irreducible: [
    bare({ reductions: ["facets", "reveals"], limits: { near: 40 } }, [arched]),
  ],
  // Two galleries over shops, from different rows
  galleried: [
    bare({ limits: { near: 5000, middle: 5000, materials: 20 } }, [
      shop,
      { ...gallery({}), storey: 2 },
      { ...gallery({ surface: "brick" }), storey: 3 },
    ]),
  ],
  // Doors onto a court
  courtly: [bare({}, [yard])],
  shut: [bare({ placements: [{ at: "storey", part: "missing" }] }, [yard])],
  // Faults that only planning or drawing finds
  torn: [bare({}, [row({ part: "torn" })]), bare()],
  empty: [bare({}, [row({ part: "hollow", reveal })]), bare()],
  // Named rows
  named: [{ ...bare(), rows: ["windows"] }],
};
const MADE: Catalogue = {
  buildings: KINDS,
  library: {
    rows: { windows: [row({ edge: "open" })] },
    finishes: {
      limed: { surfaces: { brick: "lining" } },
      dark: { surfaces: { brick: "board" } },
    },
  },
  parts: DRAWN,
  materials: {
    roof: { tile: "tile", thatch: "board" },
    wall: { brick: "brick", timber: "oak" },
    surfaces: SURFACES,
  },
  fallback: { roof: "slate", wall: "stone", ground: "stone" },
  limits: { near: 700, middle: 300, materials: 4 },
};

/** A kind, the names of lots, what differs from them, and the rest of the case */
type Trial = [string, string, Partial<Site>?, Omit<Case, "lot" | "site">?];
const several = (storeys: Point): Partial<Site> => ({ permitted: storeys });
/** One storey, and the height of it */
const ONE: Partial<Site> = { storeys: 1, height: 3 };
const TRIALS: Trial[] = [
  // Storeys, with the usual height nearest to the site's first
  ["any", "open", several([1, 4])],
  ["any", "open", { ...several([1, 4]), height: 7.5 }],
  ["any", "open", { storeys: 3 }, { whole: true }],
  ["exact", "open", { ...several([1, 4]), height: 7.5 }],
  ["any", "open", { storeys: 0 }],
  ["any", "open"],
  ["any", "open", { ...several([1, 4]), storeys: 2, height: 6 }],
  ["listed", "open", { ...several([1, 5]), height: 7.5 }],
  ["limited", "open", several([1, 6])],
  ["limited", "open", ONE],
  ["fixed", "open", several([1, 5])],
  ["fixed", "open", { storeys: 3 }],
  // Without its floor or its roof, it would have another number of storeys.
  ["pitched", "open", { ...several([1, 5]), height: 11, floor: 5 }],
  // Only the lowest have a usual height.
  ["leaning", "street", { ...several([1, 6]), height: 40 }],
  ["steep", "open", several([1, 3])],
  ["hollow", "open", several([1, 2])],
  ["hollow", "open"],
  // Grades
  ...["rich", "poor", "none", "other", undefined].map((wealthBand): Trial => [
    "graded",
    "open",
    { ...ONE, wealthBand },
  ]),
  ["graded", "open", { ...ONE, wall: "mud" }],
  ["ungraded", "open", ONE],
  ["ungraded", "open", { ...ONE, wealthBand: "poor" }],
  // Finishes
  ["finished", "open", ONE, { factors: { limed: 1000 } }],
  ["finished", "open", ONE, { factors: { limed: 0 } }],
  ["finished", "open", { ...ONE, derelict: true, wall: "timber" }],
  // A site without a band of wealth has the weight for an empty name.
  ...[undefined, "", "poor"].map((wealthBand): Trial => [
    "finished",
    "open",
    { ...ONE, seed: 1, wealthBand },
  ]),
  ["unsuited", "open", ONE],
  ["misnamed", "open", ONE],
  // Budgets
  ["second", "open", several([2, 3])],
  ["middle", "open", ONE],
  ["both", "open", { storeys: 2, height: 6 }],
  ["half", "open", { storeys: 2, height: 6 }],
  ["exactly", "open", ONE],
  ["drab", "open", ONE],
  ["large", "open", several([1, 2])],
  ["reduced", "open", ONE],
  ["repeated", "open", ONE],
  ["irreducible", "open", ONE],
  ["galleried", "street", { storeys: 3, height: 9 }],
  // Doors onto a court
  ["courtly", "mid", { ...ONE, courtDoorOptional: true }],
  ["courtly", "end", { ...ONE, courtDoorOptional: true }, { whole: true }],
  ["courtly", "end", ONE],
  ["courtly", "yard", { ...ONE, courtDoorOptional: true }],
  ["shut", "end", { ...ONE, courtDoorOptional: true }],
  // Faults
  ["torn", "open", ONE],
  ["empty", "open", ONE],
  ["named", "open", ONE],
  // Sites without a building
  ["any", "open", { ...ONE, height: 0 }],
  ["any", "open", { ...ONE, stage: "unstarted" }],
  ["any", "open", { ...ONE, stage: "removed" }],
  ["any", "open", { ...ONE, ring: box(4, 0) }],
  ["any", "open", { ...ONE, stage: "standing" }],
  // Plain blocks. Their roofs are named, unknown and absent.
  ["none", "street", {}, { whole: true }],
  ["none", "street", { roof: "slate", wall: "mud", height: 1.4 }],
  ["none", "street", { roof: "" }],
  ["none", "street", { roof: "", wall: "timber", stage: "standing" }],
  ["any", "street", { ...ONE, stage: "construction", roof: "thatch" }],
  ["any", "street", { ...ONE, stage: "ruin", terrain: [0, -1, -2, 0] }],
  ["none", "notched", { terrain: [-0.5, -1], roof: "thatch" }],
  // Their doors
  ["none", "corner past fringe unmatched part beaded crowded clockwise"],
  ["none", "splayed bend"],
];

/** Doors of a plain block that are at the end of a street, beyond it, or on a shared wall */
function doors(lot: Site): Partial<Site>[] {
  const street = at(lot.streets ?? [], 0);
  const stop = { segment: "road", side: "left", offset: 1 } as const;
  const door = (distance: number, street = 0) => ({
    stop,
    match: { street, distance },
  });
  const part = { ...street, start: 3, end: 9 };
  return [
    { entrances: [3, 9, 2.9, 9.1, 3.2].map((d) => door(d)), streets: [part] },
    { entrances: [door(5, 1), door(5)], streets: [street] },
    {
      entrances: [door(5), door(9.8), door(10), door(12), door(13.8)],
      shared: [{ edge: 0, start: 4, end: 10 }],
    },
    // Two parts of one edge with the same street, and one with another
    {
      entrances: [door(2), door(11), door(6, 1)],
      streets: [
        { ...street, end: 5 },
        { ...street, start: 5, end: 8, segment: "lane" },
      ],
    },
  ];
}

const middle = ([low, high]: Point, share: number) => {
  // Limits can be far apart to stand for none.
  return low + (Math.min(high, low + 12) - low) * share;
};
/** Sites that meet the conditions of a rule, with each kind of surroundings */
function suited(kind: string, rule: Rule | GradedRule, i: number): Site[] {
  const { when = {} } = rule;
  const plans = "grades" in rule ? rule.grades.map((g) => g.plan) : [rule];
  const rows = plans.flatMap((plan) => plan.rows ?? []);
  const hasDoor = rows.some((r) => r.reserve);
  const hasCourtDoor = rows.some((r) => r.edge === "court" && !r.sill);
  return ["free", "row", "yard", "worn"].map((name, j): Site => {
    const seed = word(i, `site.${name}`);
    const share = ((seed >>> 8) % 97) / 97;
    const across = middle(when.front ?? when.width ?? [5, 9], share);
    const along = middle(when.depth ?? when.length ?? [8, 13], 1 - share);
    const [w, d] = [across, along];
    const ring = box(w, d);
    const storeys = when.storeys ?? [1, 3];
    const lengths = [w, d, w, d];
    const whole = (edge: number) => ({
      edge,
      start: 0,
      end: at(lengths, edge),
    });
    const faces = when.party === "none" || name === "free" ? [] : [1, 3];
    const road = { segment: "road", side: "left", piece: 0 } as const;
    const door = Math.min(w / 2, 1.2 + share);
    const entrance = {
      stop: { segment: "road", side: "left", offset: 1 },
      match: { street: 0, distance: door },
    } as const;
    const site: Site = {
      id: `${kind}-${i}-${name}`,
      kind,
      seed,
      ring,
      floor: j % 2 ? 0.3 : 0,
      height: 8,
      roof: at(when.roof ?? ["tile"], j),
      wall: at(when.wall ?? ["timber"], j),
      permitted: storeys,
      wealthBand: [undefined, "poor", "middling", "rich"][(i + j) % 4],
      streets: [{ ...whole(0), ...road, margins: [0, 5] }],
      entrances: hasDoor && j % 2 ? [entrance] : [],
      shared: faces.map((edge) => whole(edge)),
      projections: [0, 1, 2, 3].map((edge) => ({
        ...whole(edge),
        distance: [1.5, 1.5],
        above: 0,
      })),
      ...(name === "yard" && {
        courtFaces: [whole(2)],
        ...(hasCourtDoor && { courtDoor: [w * (0.3 + 0.4 * share), d] }),
        courtDoorOptional: i % 3 > 0,
      }),
      ...(name === "worn" && {
        terrain: [0.3, 0.1, 0, 0.2],
        vacant: i % 2 > 0,
        derelict: i % 3 > 0,
        fire: i % 5 === 0,
        establishments: [{ id: "shop", kind: "baker" }],
      }),
    };
    // The usual height of one of its plans
    const usual = attempt(() => {
      const plan = at(plans, i + j);
      const count = Math.max(at(storeys, j), plan.storeys.length);
      const { roof } = at(planRanges(orient(site), plan, count, true), 0);
      return roof.eaves + roof.rise - site.floor;
    });
    const [low, high] = when.height ?? [0, 99];
    const height = Math.max(low, Math.min(high, usual.result ?? site.height));
    return { ...site, height };
  });
}

/**
 * The buildings of sites. `settled` are packages, and `alone` leaves out the catalogue that is made
 * here.
 */
export function buildings(rings: Rings, settled: Settled[], alone: boolean) {
  const lots: Site[] = [];
  const add = (site: Site) => lots.push(site) - 1;
  const known = furnished(rings);
  const places = new Map<string, number>();
  const named = (name: string) => {
    const lot = known.find((lot) => lot.id === name);
    if (!lot) throw Error(`Unknown lot ${name}`);
    const place = places.get(name) ?? add(lot);
    places.set(name, place);
    return place;
  };
  const made: Case[] = TRIALS.flatMap(([kind, names, site, rest]) =>
    names.split(" ").map((name) => ({
      ...rest,
      lot: named(name),
      site: { kind, ...site },
    })),
  );
  if (!alone) {
    const lot = named("street");
    const changes = doors(at(lots, lot));
    made.push(
      ...changes.map((site) => ({ lot, site: { kind: "none", ...site } })),
    );
  }
  const packages = settled.map(({ catalogue, town }) => {
    const { finishes: factors } = town ?? {};
    const sites =
      town?.sites ??
      Object.entries(resolveRows(catalogue)).flatMap(([kind, rules]) =>
        rules.flatMap((rule, i) => suited(kind, rule, i)),
      );
    const cases = sites.map((s): Case => ({ lot: add(s), site: {}, factors }));
    return { catalogue, cases };
  });
  const all = [
    ...(alone ? [] : [{ catalogue: MADE, cases: made }]),
    ...packages,
  ];
  return {
    catalogues: all.map(({ catalogue }) => catalogue),
    lots,
    cases: all.flatMap(({ catalogue, cases }, i) =>
      cases.map(({ whole, ...c }, j) => {
        const seed = c.site.kind ? { seed: word(j, "building") } : {};
        const changes = { ...seed, ...c.site };
        const site: Site = { ...at(lots, c.lot), ...changes };
        const built = attempt(() =>
          generateBuilding(catalogue, site, c.factors),
        );
        const outcome = built.result
          ? { result: building(catalogue, built.result, whole) }
          : built;
        return { catalogue: i, ...c, site: changes, ...outcome };
      }),
    ),
  };
}
