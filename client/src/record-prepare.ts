/**
 * Writes what the functions that prepare a town return, for the tests of the Rust crate
 * `tenure-prepare` to compare with. `bun run record:prepare` bundles it and runs it in Node, the
 * engine that the crate matches to the last bit.
 *
 * The first argument is the folder to write to. The rest are files with the layers of a city, whose
 * buildings are aligned instead of those made here.
 */
import { readFileSync } from "node:fs";
import {
  approach,
  bounds,
  distance,
  exit,
  fitGate,
  fitRoute,
  fits,
  footprint,
  hit,
  hits,
  meet,
  meeting,
  outline,
  overlapsWell,
  strip,
  type Route,
  type Segment,
  type Well,
} from "./access";
import { align, roundingOf } from "./align";
import type { Interval, Part, Point, Site, Vector } from "./buildings";
import {
  at,
  draw,
  frame,
  left,
  length,
  move,
  sub,
  unit,
} from "./buildings/geometry";
import { box } from "./buildings/record-footprints";
import { write as writeTo } from "./buildings/record-json";
import {
  laneDepths,
  laneRoutes,
  straightRoutes,
  wellRoutes,
  type Candidate,
} from "./infer";
import { corridor, outdoors } from "./outdoors";
import type { Fixture } from "./project";
import type { Work } from "./town";

const [folder = "../crates/tenure-prepare/tests/recordings", ...cities] =
  process.argv.slice(2);
const write = (name: string, value: object) => writeTo(folder, name, value);
const count = (n: number) => Array.from({ length: n }, (_, i) => i);
/** A repeatable number from 0 up to 1. */
const chance = (seed: number, purpose: string, i = 0) => draw(seed, purpose, i);
/** One of a list, which can have `undefined` in it. */
const pick = <T>(seed: number, purpose: string, list: T[], i = 0): T =>
  list[Math.floor(chance(seed, purpose, i) * list.length)] as T;
/** A whole number of steps from one number up to another. */
const between = (
  seed: number,
  purpose: string,
  low: number,
  high: number,
  step = 0.25,
) => low + step * Math.floor((chance(seed, purpose) * (high - low)) / step);

/** Directions to turn everything to. The first two leave whole numbers whole. */
const turns: Point[] = [[1, 0], [0, 1], [0.6, 0.8], unit([5, -2])];
/** Turn and move a point, or a direction if it isn't moved. */
const turned =
  (axis: Point, by: Point = [0, 0]) =>
  ([x, y]: Point): Point =>
    move(move(by, axis, x), left(axis), y);

const lots: Record<string, Point[]> = {
  plain: box(12, 30),
  oblique: [
    [0, 0],
    [12, 0],
    [12, 26],
    [0, 31],
  ],
  // It has points along two sides, and turns back on itself.
  notched: [
    [0, 0],
    [6, 0],
    [12, 0],
    [12, 30],
    [7, 30],
    [7, 24],
    [3, 24],
    [3, 30],
    [0, 30],
    [0, 15],
  ],
};
type Lot = keyof typeof lots;

/** An item by its name */
const named = <T>(items: Record<string, T>, name: string): T => {
  const item = items[name];
  if (item === undefined) throw Error(`Missing ${name}`);
  return item;
};

/** A house across the front of a lot, with a shed, a neighbour and two wells */
function yard(seed: number) {
  const place = turned(
    pick(seed, "turn", turns),
    seed % 3 ? [0, 0] : [51234.7, -8765.4],
  );
  const direction = turned(pick(seed, "turn", turns));
  const site = (id: string, ring: Point[], more: Partial<Site> = {}): Site => ({
    id,
    kind: "house",
    seed: 1,
    ring: ring.map(place),
    floor: 0,
    height: 6,
    wall: "stone",
    roof: "tile",
    ...more,
  });
  const width = pick(seed, "width", [9, 12]);
  const interval = (edge: number, start: number, end: number): Interval => ({
    edge,
    start,
    end,
  });
  // The door is in the third wall, which runs from its right to its left.
  const u = between(seed, "door", 0.5, width);
  const taken = pick(seed, "taken", [
    undefined,
    undefined,
    interval(2, 0, 2),
    interval(2, width - 2, width),
    interval(0, 0, width),
    // These end and start near the door.
    interval(2, 0, width - u - between(seed, "gap", 0, 0.75)),
    interval(2, width - u + between(seed, "gap", 0, 0.75), width),
  ]);
  const street = pick(seed, "street", [
    undefined,
    undefined,
    interval(2, width - 3, width),
  ]);
  const face = pick(seed, "face", [
    undefined,
    undefined,
    interval(2, 1, width - 1),
    interval(2, 0, 2.5),
    interval(1, 0, 8),
  ]);
  const courtDoor = pick(seed, "court", [
    undefined,
    undefined,
    undefined,
    place([u, 8]),
    place([u + 1, 8]),
  ]);
  const house = site("house", box(width, 8), {
    shared: taken && [taken],
    streets: street && [
      { ...street, segment: "lane", side: "left", piece: 0, margins: [0, 1] },
    ],
    courtFaces: face && [face],
    courtDoor,
  });
  const apart = (purpose: string, size: number): Point[] => {
    const [x, y] = [
      between(seed, `${purpose} x`, 0, 9),
      pick(seed, purpose, [8, between(seed, `${purpose} y`, 12, 26)]),
    ];
    return box(size, size).map((p) => move(p, [x, y], 1));
  };
  const sites = [
    site("neighbour", [
      [12, 0],
      [20, 0],
      [20, 14],
      [12, 14],
    ]),
    house,
    ...(seed % 4 ? [] : [site("shed", apart("shed", 3))]),
  ];
  // Some wells are in line with the door, some are beside it, and some are behind the wall.
  const wells = ["first", "second"].map((id): Well => ({
    id,
    point: place(
      pick(seed, id, [
        [between(seed, `${id} x`, 0, 12), between(seed, `${id} y`, 9, 28)],
        [between(seed, `${id} x`, 0, 12), between(seed, `${id} y`, 26, 29)],
        [u + between(seed, `${id} x`, -1, 1), between(seed, `${id} y`, 11, 28)],
        [
          u + between(seed, `${id} x`, -1.75, 2),
          between(seed, `${id} y`, 9, 10.5),
        ],
        [u, between(seed, `${id} y`, 4.1, 8)],
      ]),
    ),
    axis: direction([1, 0]),
  }));
  const lot = named(lots, pick(seed, "lot", Object.keys(lots) as Lot[]));
  return {
    place,
    direction,
    u,
    lot: lot.map(place),
    sites,
    wells: wells.slice(0, pick(seed, "wells", [0, 1, 2])),
  };
}
/** A route across a yard. Some fit, and there are some with each kind of fault. */
function route(
  { place, u, lot, sites, wells }: ReturnType<typeof yard>,
  seed: number,
) {
  const rear = pick(seed, "rear", [30, 24, 20, 28.5]);
  const bend = between(seed, "bend", 9, 20),
    aside = between(seed, "aside", 1, 11);
  const path = pick(seed, "path", [
    [
      [u, 8],
      [u, rear],
    ],
    [
      [u, 8],
      [u, bend],
      [aside, bend],
      [aside, rear],
    ],
    [
      [u, 8],
      [u + 0.5, rear],
    ],
    [
      [u, 8],
      [u, bend],
      [aside, bend],
    ],
    [[u, 8]],
    [
      [u, 8],
      [u, 8],
    ],
    [
      [u, 8],
      [12, bend],
    ],
  ] as Point[][]).map(place);
  const well = wells.length && chance(seed, "to a well") < 0.5;
  const last = at(path, -1);
  const target = pick(seed, "target", ["first", "second", "third"]);
  // Half of the routes to a well end near it.
  const goal = wells.find((w) => w.id === target);
  if (well && goal && path.length > 2 && chance(seed, "near") < 0.7)
    path[path.length - 1] = move(
      goal.point,
      sub(last, goal.point),
      Math.min(1, 2 / Math.max(1e-3, length(sub(last, goal.point)))),
    );
  const start = pick(seed, "start", ["house", "house", "house", "barn"]);
  const route: Route = {
    structure: start,
    path: seed % 40 ? path : [],
    well: well ? target : undefined,
  };
  const lane = pick(seed, "lane", [
    undefined,
    undefined,
    box(16, 40).map((p) => place(sub(p, [2, 0]))),
  ]);
  return { route, lane, fit: fitted(lot, sites, route, wells, lane) };
}
function fitted(
  ...[lot, sites, route, wells, lane]: Parameters<typeof fitRoute>
) {
  const fit = fitRoute(lot, sites, route, wells, lane);
  return typeof fit === "string"
    ? fit
    : [
        fit.strips.map(({ shape, line }) => [shape, line]),
        [fit.face.edge, fit.face.start, fit.face.end],
        sites.some((s) => s.courtFaces?.includes(fit.face)),
      ];
}
/** Routes that a random yard seldom has */
function corners() {
  const { sites } = yard(0);
  const house: Site = {
    ...at(sites, 1),
    ring: box(9, 8),
    shared: undefined,
    streets: undefined,
    courtFaces: undefined,
    courtDoor: undefined,
  };
  const wide = { ...house, ring: box(12, 8) };
  const well: Well = { id: "first", point: [9.8, 6.9], axis: [1, 0] };
  const tries: [Point[], Site, Point[], Well[], Point[]?, string?][] = [
    // The last step to the well is over a corner of the house.
    [
      box(12, 30),
      house,
      [
        [7.5, 8],
        [7.5, 9.1],
        [8.9, 9.1],
      ],
      [well],
    ],
    // The door is beside the well, and the step to it is slanted.
    [box(12, 30), house, [[7, 8]], [{ ...well, point: [8.6, 9.2] }]],
    // A bend is on a slanted boundary, and the lane goes on past it.
    [
      named(lots, "oblique"),
      wide,
      [
        [6, 8],
        [6, 28.5],
        [3, 27],
      ],
      [],
      box(12, 40),
    ],
    // The boundary cuts off a corner of the path before the path starts.
    [
      [
        [0, 0],
        [12, 0],
        [12, 8],
        [4, 30],
        [0, 30],
      ],
      wide,
      [
        [11.8, 8],
        [11.8, 8.55],
      ],
      [],
      box(20, 40),
    ],
    // A well without a name is none.
    [
      box(12, 30),
      wide,
      [
        [6, 8],
        [6, 30],
      ],
      [well],
      undefined,
      "",
    ],
  ];
  return tries.map(([lot, site, path, wells, lane, name]) => {
    const route: Route = {
      structure: site.id,
      path,
      well: name ?? (wells.length ? well.id : undefined),
    };
    const list = [site];
    return {
      lot,
      sites: list.map(sited),
      wells,
      route,
      lane,
      fit: fitted(lot, list, route, wells, lane),
    };
  });
}
/** What the functions read of a site */
const sited = ({ id, ring, shared, streets, courtFaces, courtDoor }: Site) => ({
  id,
  ring,
  shared,
  streets,
  courtFaces,
  courtDoor,
});
/** A path and a fence, which often meet at a corner or run along one line. */
function crossing(seed: number) {
  const place = turned(pick(seed, "turn", turns));
  const point = (i: number): Point =>
    place([
      between(seed, `x ${i}`, 0, 4, 0.5),
      between(seed, `y ${i}`, 0, 3, 0.5),
    ]);
  const [a, b, c, d] = [0, 1, 2, 3].map(point) as [Point, Point, Point, Point];
  const fence: Segment = [c, length(sub(d, c)) ? d : place([5, 0])];
  const along = unit(sub(fence[1], c));
  const side = pick(seed, "side", [0, 0.57, 0.6, 0.69 - 1e-8, 0.69, 0.691]);
  const ends = pick(seed, "ends", [
    [a, b],
    [a, b],
    // Beside the fence, and across the line of it near its end
    [move(c, left(along), side), move(fence[1], left(along), side)],
    [move(c, along, -side), move(move(c, along, -side), left(along), 2)],
  ] as Segment[]);
  // The middle of a bend is a point, which can be on the fence.
  const line: Segment =
    seed % 9 ? ends : [pick(seed, "bend", [a, c]), pick(seed, "bend", [a, c])];
  const path = { shape: strip(...ends).shape, line };
  const found = meeting(path, fence);
  const post = pick(seed, "post", [
      move(c, sub(fence[1], c), chance(seed, "gate")),
      move(c, along, 0.76 - 1e-8),
    ]),
    out = length(sub(b, a)) ? unit(sub(b, a)) : place([0.6, -0.8]);
  const gate = fitGate(fence, post, out);
  return {
    path: [ends, line],
    fence,
    meeting: found && [found.from, found.to, found.how],
    // The second fence is along the middle of the strip.
    hits: hits(path, [fence, ends]),
    gate: [post, out, typeof gate === "string" ? gate : [gate.at, gate.axis]],
    ray: [a, sub(b, a)],
    hit: hit(a, sub(b, a), fence),
  };
}

function access() {
  const parts: Record<string, Part> = {
    trough: {
      size: [2, 1, 1],
      stretch: [],
      clearance: [
        [-1.1, 0, -0.4],
        [1, 1, 0.6],
      ],
      near: mesh,
      middle: mesh,
    },
  };
  write("access", {
    crossings: count(400).map(crossing),
    rings: Object.values(lots).flatMap((ring, i) =>
      turns.map((axis, j) => {
        const lot = ring.map(turned(axis));
        const seed = 10 * i + j;
        const points = count(12).map((k) =>
          turned(axis)([
            16 * chance(seed, "x", k) - 2,
            36 * chance(seed, "y", k) - 3,
          ]),
        );
        const well: Well = { id: "well", point: at(points, 0), axis };
        // One is on the rim of the well.
        points.push(move(well.point, axis, 1.2));
        return {
          lot,
          axis,
          outline: outline(lot),
          bounds: Object.values(bounds(lot, 0.5)),
          points: points.map((p) => {
            const step = approach(p, well);
            return [
              p,
              distance(p, lot),
              overlapsWell(lot, p),
              exit(lot, p, axis),
              step && [step.shape, step.line],
            ];
          }),
        };
      }),
    ),
    meetings: count(60).map((seed) => {
      const [a, b] = [0, 1].map((i) =>
        box(2, 3).map((p) =>
          move(
            p,
            [
              pick(seed, "x", [0, 1, 2, 3], i),
              pick(seed, "y", [0, 1, 3, 6], i),
            ],
            1,
          ),
        ),
      ) as [Point[], Point[]];
      return [a, b, meet(bounds(a), bounds(b)), fits(a, box(5, 9), [b])];
    }),
    rooms: rooms.map(([shape, ring, blocked]) => [
      shape,
      ring,
      blocked,
      fits(shape, ring, blocked),
    ]),
    parts,
    footprints: ["trough", "fence", "hurdle", "end-post", "well"].flatMap(
      (part) =>
        [undefined, [2, 3, 0.5] as Vector].flatMap((scale) =>
          [undefined, parts].map((known) => [
            part,
            scale,
            known !== undefined,
            footprint(known, part, [3, 4], [0.6, 0.8], scale),
          ]),
        ),
    ),
    // A path without a length, and shapes without corners
    empty: [
      corridor([1, 2], [1, 2], 3),
      Object.values(bounds([])),
      distance([0, 0], []),
    ],
  });
}
/** Shapes in rings with a notch that isn't seen from the shape's corners, and one that is blocked */
const rooms: [Point[], Point[], Point[][]][] = [
  [
    box(2, 2).map((p) => move(p, [2, 2], 1)),
    [
      [0, 0],
      [6, 0],
      [6, 6],
      [3, 3],
      [0, 6],
    ],
    [],
  ],
  [
    box(4, 2).map((p) => move(p, [1, 1], 1)),
    [
      [0, 0],
      [6, 0],
      [6, 6],
      [3.1, 6],
      [3, 0.5],
      [2.9, 6],
      [0, 6],
    ],
    [],
  ],
  [box(2, 2), box(6, 6), [box(1, 1).map((p) => move(p, [4, 4], 1))]],
  [box(2, 2), box(6, 6), [box(1, 1).map((p) => move(p, [1.5, 1], 1))]],
];
const mesh = {
  path: "trough.glb",
  triangles: 1,
  bindings: {},
  colourScale: 1,
  attributes: [],
};

const candidates = (list: Candidate[]) =>
  list.map(({ route: { structure, path, gate, well }, gates }) => [
    structure,
    path,
    gate,
    well,
    gates.map((g) => [g.at, g.axis]),
  ]);
function paths() {
  write("paths", {
    yards: count(210).map((seed) => {
      const found = yard(seed);
      const { place, direction, u, lot, sites, wells } = found;
      const doors = [u, u + 1.5, u - 3].map((x) => place([x, 8]));
      const out = direction([0, 1]),
        back = direction([-1, 0]);
      const line = (y: number, slope: number): Segment => [
        place([0, y]),
        place([12, y + slope]),
      ];
      const fences = [line(30, 0), line(12, 0), line(18, 9), line(9, 40)].slice(
        0,
        pick(seed, "fences", [0, 1, 2, 3, 4]),
      );
      const site = at(sites, 1);
      const base = frame(lot, back);
      const [from, to] = [between(seed, "from", 0, 6), 9];
      const depth = pick(seed, "depth", [22, 6, 2.6, 2.5]);
      const end = place([between(seed, "end", 0, 12), 25]);
      const well = wells[0];
      return {
        lot,
        sites: sites.map(sited),
        wells,
        routes: [1000, 2000].map((n) => route(found, seed + n)),
        doors,
        out,
        back,
        fences,
        straight: [true, false].map((gated) =>
          candidates(
            straightRoutes(lot, site, sites, wells, fences, doors, out, gated),
          ),
        ),
        wellRoutes: candidates(
          wellRoutes(lot, site.id, at(doors, 0), out, wells),
        ),
        lane: [
          from,
          to,
          depth,
          laneDepths(base, from, to, depth, wells),
          end,
          well &&
            candidates(
              laneRoutes(site.id, doors, (p) => move(p, out, 15), end, well),
            ),
        ],
      };
    }),
    corners: corners(),
  });
}

type Layers = Pick<Fixture["layers"], "parcels" | "structures">;
const whole = ([x, y]: Point): Point => [Math.round(x), Math.round(y)];
/** Rows of lots on a slanted street, recorded to whole decimetres */
function terrace(seed: number): Layers {
  const turn = turned(
    pick(seed, "slant", [...turns, unit([20, 1]), unit([3, 2])]),
    [between(seed, "east", 0, 400, 1), between(seed, "north", 0, 400, 1)],
  );
  // The sides between lots can lean away from the street.
  const lean = pick(seed, "lean", [0, 0, 0.3, 3]);
  const place = ([x, y]: Point) => turn([x + lean * y, y]);
  const parcels: Layers["parcels"] = [],
    structures: Layers["structures"] = [];
  for (const row of [0, 1]) {
    let x = row * between(seed, "stagger", 0, 40, 5);
    for (const i of count(3)) {
      const name = `${row}-${i}`;
      const width = 60 + 5 * Math.floor(12 * chance(seed, `width ${row}`, i));
      const [south, north] = row ? [200, 350] : [0, 200];
      const ring: Point[] = [
        [x, south],
        [x + width, south],
        [x + width, north],
        [x, north],
      ];
      const corners = ring.map((p) => whole(place(p)));
      // A house of the whole width, or one that is apart from a side
      const inset = pick(seed, `inset ${row}`, [0, 0, 0, 1, 2, 5, 30], i),
        depth = pick(seed, `depth ${row}`, [50, 80, 95, 200, 260], i);
      const [low, high] = row ? [north - depth, north] : [south, south + depth];
      const walls: Point[] = [
        [x + inset, low],
        [x + width, low],
        [x + width, high],
        [x + inset, high],
      ];
      const footprint = walls.map((p) => whole(place(p)));
      const odd = pick(seed, `odd ${row}`, count(16), i);
      if (odd === 1) footprint.splice(1, 0, at(footprint, 0));
      if (odd === 2) footprint[2] = move(at(footprint, 2), [0.5, 0], 1);
      if (odd === 3) footprint.reverse();
      // Points along a wall and a side, and a wall with a corner in it
      if (odd === 4)
        footprint.splice(
          2,
          0,
          whole(place([x + width, low + 0.4 * (high - low)])),
        );
      if (odd === 5)
        corners.splice(2, 0, whole(place([x + width, south + 70])));
      if (odd === 6)
        footprint[0] = move(at(footprint, 0), whole(place([1, 1])), 0);
      if (odd === 10) corners.splice(1, 0, at(corners, 0));
      if (odd === 7) footprint[1] = whole(place([x + width + 2, low]));
      if (odd === 8) footprint[3] = whole(place([x + inset + 9, high]));
      const survey = pick(seed, `survey ${row}`, count(8), i);
      const middle = whole(place([x + width / 2, row ? low : high]));
      const wall = (t: number) =>
        move(at(footprint, 1), sub(at(footprint, 2), at(footprint, 1)), t);
      parcels.push({
        id: name,
        ring: corners,
        routes:
          survey === 1
            ? [{ structure: name, path: [middle, whole(place([x, 190]))] }]
            : undefined,
        fences:
          survey === 2
            ? [[wall(0.5), at(corners, 0)]]
            : survey === 3
              ? [[at(corners, 2), at(corners, 3)]]
              : undefined,
      });
      structures.push({
        id: name,
        parcel: odd === 9 ? "lost" : name,
        kind: "house",
        footprint,
        height: 60,
      });
      x += width;
    }
  }
  return { parcels, structures };
}
/** A building on the first of some lots */
const joint = (footprint: Point[], ...rings: Point[][]): Layers => ({
  parcels: rings.map((ring, i) => ({ id: `${i}`, ring })),
  structures: [
    { id: "house", parcel: "0", kind: "house", footprint, height: 60 },
  ],
});
/** A lot below a side, which runs back from the first point to the second */
const below = (a: Point, b: Point): Point[] => [
  a,
  b,
  [b[0], -200],
  [a[0], -200],
];
/** Buildings and neighbours that random rows of lots seldom have */
function joints(): Layers[] {
  const lot: Point[] = [
    [0, 0],
    [200, 20],
    [190, 120],
    [-10, 100],
  ];
  const back: Point[] = [
    [70, 108],
    [-10, 100],
  ];
  const plain: Point[] = [[0, 0], [80, 8], ...back];
  // They are a little above the first side of the lot and a little below it.
  const above = below([40, 5], [-300, -29]),
    under = below([400, 39], [40, 3]);
  return [
    // A corner that is as far from one side as from the other
    joint(
      [
        [1, 1],
        [11, 6],
        [16, 16],
        [6, 11],
      ],
      [
        [0, 0],
        [20, 10],
        [30, 30],
        [10, 20],
      ],
    ),
    // A neighbour that is beside the lot's side but not the building
    joint(plain, lot, below([500, 51], [150, 16])),
    // Two lots in one place
    joint(
      plain,
      lot,
      below([210, 22], [-10, 0]),
      below([500, 49], [-100, -11]),
    ),
    // A wall in two parts, each beside a neighbour of its own
    joint([[0, 0], [40, 4], [80, 8], ...back], lot, above, under),
    // The same with a step between them, which would turn round
    joint([[0, 0], [40, 4], [40, 5], [80, 9], ...back], lot, above, under),
    // A notch whose tip is nearer to the wall than the wall would move
    joint(
      [
        [0, 0],
        [80, 8],
        [70, 108],
        [47, 105],
        [45, 5],
        [43, 105],
        [-10, 100],
      ],
      lot,
      below([400, 41], [-300, -29]),
    ),
    // A neighbour that doesn't overlap the lot's box
    joint(
      [
        [0, 0],
        [200, 1],
        [200, 80],
        [0, 80],
      ],
      [
        [0, 0],
        [200, 1],
        [200, 100],
        [0, 100],
      ],
      below([200, 0], [-200, -1]),
    ),
  ];
}
/** Buildings put on the sides of their lots, from the files or from the towns made here */
function alignments() {
  const layers = cities.length
    ? cities.map((path): Layers => {
        const file = JSON.parse(readFileSync(path, "utf8"));
        return file.layers ?? file;
      })
    : [
        ...joints(),
        ...count(150).map(terrace),
        // A house with a corner near its lot's, where only one of the two walls is on a side
        terrace(461),
        // Two lots and two buildings with one id
        ...count(3).map((seed): Layers => {
          const [a, b] = [terrace(seed + 150), terrace(seed + 160)];
          return {
            parcels: [...a.parcels, ...b.parcels],
            structures: [...a.structures, ...b.structures],
          };
        }),
        { parcels: [], structures: at([terrace(0)], 0).structures },
      ];
  write("align", {
    towns: layers.map(({ parcels, structures }) => {
      const found = align({ parcels, structures } as Fixture["layers"]);
      return {
        layers: {
          parcels: parcels.map(({ id, ring, routes, fences }) => ({
            id,
            ring,
            routes: routes?.map(({ path }) => ({ path })),
            fences,
          })),
          structures: structures.map(({ id, parcel, footprint }) => ({
            id,
            parcel,
            footprint,
          })),
        },
        // Only what moved
        moved: found.layers.structures.flatMap(({ footprint }, i) =>
          footprint === structures[i]?.footprint ? [] : [[i, footprint]],
        ),
        held: Array.from(found.held).sort(([a], [b]) => (a < b ? -1 : 1)),
      };
    }),
    rounding: [...turns, [-0.6, 0.8], [1e-9, 1], [9e-10, 1], [0.5, -9e-10]].map(
      (v) => [v, roundingOf(v as Point)],
    ),
  });
}

/** The works that some patches and objects make, beside ponds and without them */
function works() {
  const pond = (x: number, y: number, size = 4) =>
    box(size, size).map((p) => move(p, [x, y], 1));
  const ponds: Point[][] = [
    [
      [2, 2],
      [7, 3],
      [6, 8],
      [4, 5],
      [1, 7],
    ],
    pond(10, 0).reverse(),
    pond(40, 40),
  ];
  const patches: [string, Point[], number][] = [
    ["mud", box(12, 9), 0.1],
    ["mud", box(12, 9).reverse(), 0.1],
    ["grass", pond(20, 20), 0],
    ["earth", pond(3, 3, 1), 0],
    [
      "mud",
      [
        [0, 0],
        [14, 0],
        [14, 10],
        [8, 10],
        [8, 4],
        [0, 4],
      ],
      -0.2,
    ],
    // It only touches a pond.
    ["earth", pond(14, 0), 0.02],
    ["earth", [], 0],
  ];
  write("outdoors", {
    ponds,
    patches,
    works: [undefined, [], ponds].map((ponds) => {
      const list: Work[] = [
        { id: "first", kind: "mud", ring: box(1, 1), height: 0 },
      ];
      const { place, strip, patch } =
        ponds === undefined ? outdoors(list) : outdoors(list, 7, ponds);
      for (const [kind, ring, height] of patches) patch(kind, ring, height);
      strip([0, 1], [12, 6], 1.5, 0.03);
      place("willow", [3, 4]);
      place("stall", [3, 4], [0, 1], [1, 2, 0.5], 0.2, "fair");
      return list;
    }),
  });
}

if (!cities.length) {
  access();
  paths();
  works();
}
alignments();
