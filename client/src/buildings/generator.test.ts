import { expect, test } from "bun:test";
import four from "../../../docs/examples/tileset/four-storeys.json";
import france from "../../../docs/examples/tileset/france.json";
import rome from "../../../docs/examples/tileset/rome.json";
import library from "../../../docs/examples/tileset/library.json";
import manifest from "../../../docs/examples/tileset/tileset.json";
import { area, at, on, word } from "./geometry";
import {
  generateBuilding,
  roofHeight,
  type Catalogue,
  type Drawing,
  type NamedRule,
  type Part,
  type Point,
  type Row,
  type Rule,
  type Site,
} from "tenure-client/buildings";
import { pack } from "./shell";

function box(w: number, d: number): Point[] {
  return [
    [0, 0],
    [w, 0],
    [w, d],
    [0, d],
  ];
}
function site(
  ring: Point[],
  height: number,
  storeys: number,
  wall = "timber",
  kind = "house",
): Site {
  const end = at(ring, 1)[0];
  return {
    ring,
    height,
    storeys,
    wall,
    kind,
    id: "test",
    floor: 0,
    roof: "tile",
    seed: 1,
    streets: [
      {
        edge: 0,
        start: 0,
        end,
        segment: "road",
        side: "left",
        piece: 0,
        margins: [0, 5],
        paving: [0, 4],
      },
    ],
    projections: [{ edge: 0, start: 0, end, distance: [2, 2], above: 0 }],
  };
}
function part(surface: string, triangles = 24): Part {
  return {
    size: [1, 1, 0.1],
    stretch: ["x", "y"],
    clearance: [
      [-0.5, 0, 0],
      [0.5, 1, 0.1],
    ],
    near: {
      path: "fixture.glb",
      bindings: { wood: surface },
      colourScale: 1.37,
      triangles,
      attributes: [],
    },
    middle: { surface, region: "panel", size: [1, 1], pivot: [0.5, 0] },
  };
}
function catalogue(buildings: unknown): Catalogue {
  const parts = Object.fromEntries(
    [
      "window",
      "shopfront",
      "shuttered-window",
      "gallery-door",
      "stair-door",
    ].map((k) => [k, part("oak")]),
  );
  const sheet = {
    baseColour: { width: 256, height: 256 },
    regions: { panel: { origin: [0, 0] as Point, size: [128, 128] as Point } },
  };
  return {
    buildings: structuredClone(buildings) as Catalogue["buildings"],
    library: library as Catalogue["library"],
    limits: manifest.limits,
    fallback: manifest.fallback,
    parts: { ...parts, "oak-post": part("oak", 60) },
    materials: {
      roof: { tile: "tile", thatch: "straw" },
      wall: { timber: "oak", stone: "stone" },
      surfaces: {
        oak: sheet,
        tile: {
          baseColour: sheet.baseColour,
          regions: {
            course: { origin: [0, 64], size: [256, 64], repeat: [12, 0.12] },
          },
        },
      },
    },
  };
}
const stair = {
  stop: { segment: "road", side: "left", offset: 9 },
  match: { street: 0, distance: 8.5 },
} as const;
function verify(d: Drawing) {
  let count = 0;
  for (const batch of d.batches) {
    const n = batch.skyVis.length;
    expect(batch.position.every(Number.isFinite)).toBe(true);
    expect(batch.normal.every(Number.isFinite)).toBe(true);
    expect(batch.uv.every(Number.isFinite)).toBe(true);
    expect(batch.position.length).toBe(3 * n);
    expect(batch.normal.length).toBe(3 * n);
    expect(batch.uv.length).toBe(2 * n);
    if (batch.band) expect(batch.band.length).toBe(3 * n);
    if (batch.opening) expect(batch.opening.length).toBe(4 * n);
    if (batch.lining) expect(batch.lining.length).toBe(3 * n);
    expect(batch.indices.every((i) => i >= 0 && i < n)).toBe(true);
    count += batch.indices.length / 3;
  }
  for (const i of d.instances) count += i.mesh.triangles;
  expect(d.triangles).toBe(count);
}
function planned(c: Catalogue, s: Site, near = 1500, middle = 200) {
  const result = generateBuilding(c, s);
  if (!result.plan || !result.near || !result.middle)
    throw new Error(JSON.stringify(result.diagnostics));
  expect(result.near.triangles).toBeLessThanOrEqual(near);
  expect(result.middle.triangles).toBeLessThanOrEqual(middle);
  verify(result.near);
  verify(result.middle);
  const keys = (d: Drawing) =>
    new Set([
      ...d.instances.map((i) => i.key),
      ...d.batches.flatMap((b) => b.features.map((f) => f.key)),
    ]);
  expect(keys(result.near)).toEqual(keys(result.middle));
  expect(structuredClone(result)).toEqual(result);
  const again = generateBuilding(c, s);
  expect(again.middle).toEqual(result.middle);
  expect(again.near).toEqual(result.near);
  return { ...result.plan, near: result.near, middle: result.middle };
}

test("seeded choices and frame sequences use the published keys", () => {
  expect(word(517742415, "grade")).toBe(3012781590);
  expect(word(517742415, "roof.pitch", 0)).toBe(1614204707);
  expect(pack([0, 2, 1, 3])).toBe(216);
});
test("French jetties follow the adjacent walls at both detail levels", () => {
  const s = site(
    [
      [0, 0],
      [6, 0],
      [6, 8],
      [-6, 8],
    ],
    12,
    3,
  );
  s.shared = [{ edge: 1, start: 0, end: 8 }];
  const p = planned(catalogue(france), s);
  const floors = at(p.ranges, 0).floors;
  expect(at(at(floors, 1).ring, 0)[0]).toBeCloseTo(0.3);
  expect(at(at(floors, 1).ring, 0)[1]).toBeCloseTo(-0.4);
  expect(at(at(floors, 1).ring, 1)).toEqual([6, -0.5]);
  expect(at(at(floors, 2).ring, 0)[0]).toBeCloseTo(0.45);
  expect(at(at(floors, 2).ring, 1)).toEqual([6, -0.75]);
  expect(p.openings.every((o) => o.edge !== 1)).toBe(true);
  expect(p.middle.reductions).toContain("bands");
  expect(p.middle.batches.find((b) => b.surface === "frame")?.band).toContain(
    216,
  );
  expect(p.middle.batches.find((b) => b.surface === "tile")?.band).toContain(
    0.25,
  );
});
test("a partial range seam leaves the upper wall and the remaining frontage exposed", () => {
  const p = planned(
    catalogue(rome),
    site(
      [
        [0, 0],
        [10, 0],
        [10, 6],
        [4, 6],
        [4, 12],
        [0, 12],
      ],
      7.7,
      2,
      "stone",
    ),
    1500,
    350,
  );
  expect(p.ranges.map((r) => area(at(r.floors, 0).ring))).toEqual([60, 24]);
  const rear = at(p.ranges, 1);
  expect(rear.floors).toHaveLength(1);
  const spans = at(at(at(p.ranges, 0).floors, 0).sides, 2).spans;
  expect(spans.map((s) => [s.neighbour, s.end - s.start])).toEqual([
    [undefined, 6],
    [1, 4],
  ]);
  const batch = p.near.batches.find((b) => b.surface === "plaster");
  const seamHeight = roofHeight(rear.roof, [0, 6]);
  expect(
    batch?.position.some(
      (v, i) => i % 3 === 2 && Math.abs(v - seamHeight) < 1e-8,
    ),
  ).toBe(true);
  expect(seamHeight).toBeGreaterThan(roofHeight(rear.roof, [0, 12]));
});
test("the rear depth test is inclusive", () => {
  for (const depth of [12.499, 12.5]) {
    const p = planned(
      catalogue(rome),
      site(box(10, depth), 7.7, 2, "stone"),
      1500,
      350,
    );
    expect(p.ranges.length).toBe(depth === 12.5 ? 2 : 1);
  }
});
test("one grade controls all floors and projections accumulate", () => {
  const s = site(box(6, 8), 15, 4);
  const c = catalogue(four);
  for (const [seed, band, limit, expected] of [
    [1, "", 1, -0.6],
    [1, "", 0.45, -0.45],
    [3, "", 1, 0],
    [1, "rich", 1, 0],
  ] as const) {
    const p = planned(
      c,
      {
        ...s,
        seed,
        wealthBand: band,
        projections: [
          { edge: 0, start: 0, end: 6, distance: [limit, limit], above: 0 },
        ],
      },
      1500,
      650,
    );
    const { floors, roof } = at(p.ranges, 0);
    expect(at(at(floors, -1).ring, 0)[1]).toBeCloseTo(expected);
    // Only the timber grade's front gable has room for a board.
    expect(roof.boards ?? []).toHaveLength(expected === -0.6 ? 1 : 0);
  }
});
test("a hall has four rows of twelve supports and two equal hips", () => {
  const s = site(box(20, 48), 15, 1, "timber", "market-hall"),
    c = catalogue(france);
  const p = planned(c, s, 4500, 400);
  expect(p.parts).toHaveLength(48);
  const r = at(p.ranges, 0);
  expect(r.hall?.count).toBe(11);
  expect(r.hall?.rows.map(([a]) => a[0])).toEqual([20, 15, 5, 0]);
  expect(r.roof.hips).toEqual([4.4, 4.4]);
  expect(generateBuilding(c, { ...s, kind: "barn" }).mode).toBe("massing");
});
test("shops flank the stair door and only the enclosed gallery projects", () => {
  const s = site(box(17, 12), 14, 4, "brick", "insula");
  s.entrances = [stair];
  const c = catalogue(rome);
  const p = planned(c, s, 5500, 1750);
  expect(
    p.openings.filter((o) => o.entrance === 0).map((o) => o.centre),
  ).toEqual([8.5]);
  const shops = p.openings.filter((o) => o.part === "shopfront");
  expect(shops).toHaveLength(4);
  for (const o of shops) expect(o.width).toBeCloseTo(2.9375);
  expect(at(p.galleries, 0).runs.map((r) => [r.start, r.end, r.out])).toEqual([
    [0.5, 4.5, 0],
    [4.5, 12.5, 1.2],
    [12.5, 16.5, 0],
  ]);
  expect(p.openings.filter((o) => o.part === "gallery-door")).toHaveLength(2);
  expect(
    p.openings
      .filter((o) => o.part === "shuttered-window")
      .every((o) => o.out === 1.2),
  ).toBe(true);
  const rule = c.buildings.insula?.[0] as Rule;
  rule.limits = { near: 5500, middle: p.middle.triangles - 1 };
  const reduced = planned(c, s, 5500, 1750);
  const attr = reduced.middle.batches.find((b) => b.opening)?.opening ?? [];
  expect(attr.some((v, i) => i % 4 === 2 && v < 0 && at(attr, i + 1) < 0)).toBe(
    true,
  );
  expect(reduced.near.reductions).toEqual([]);
});

const plain: Rule = {
  layout: "single",
  storeys: [{ support: "wall", surface: "oak", height: [2, 4], repeat: true }],
  roof: { family: "flat", surface: "tile" },
};
const row = {
  edge: "street",
  storey: 1,
  spacing: 2,
  pier: 0.5,
  sill: 0,
  head: 2,
  shape: "flat",
  part: "window",
} as const;
function rules(...rules: Rule[]) {
  return catalogue({ house: rules });
}

test("a door on a subdivision retains the selected edge in either winding", () => {
  const ring: Point[] = [
    [0, 0],
    [3, 0],
    [6, 0],
    [6, 8],
    [0, 8],
  ];
  const c = rules({
    ...plain,
    when: { shape: "rectangle", front: [6, 6], depth: [8, 8] },
    rows: [
      { ...row, reserve: { at: "entrance", part: "stair-door", width: 1 } },
    ],
  });
  for (const reverse of [false, true]) {
    const s = site(reverse ? ring.toReversed() : ring, 3, 1);
    const front = at(s.streets ?? [], 0);
    s.streets = [
      { ...front, edge: reverse ? 3 : 0, end: 3 },
      { ...front, edge: reverse ? 2 : 1, end: 3 },
      { ...front, edge: reverse ? 1 : 2, end: 8 },
    ];
    s.projections = s.streets.map(({ edge, end }) => ({
      edge,
      start: 0,
      end,
      distance: [1, 1],
      above: 0,
    }));
    s.entrances = [
      { stop: stair.stop, match: { street: 1, distance: reverse ? 3 : 0 } },
    ];
    const p = planned(c, s);
    const doors = p.parts.filter((o) => o.role === "entrance");
    expect(doors.map((o) => o.position)).toEqual([[3, 0, 0]]);
    expect(at(doors, 0).edge).toBe(reverse ? 2 : 1);
    expect(at(at(at(p.ranges, 0).floors, 0).sides, 0).length).toBe(6);
    const fallback = generateBuilding(rules(plain), s);
    expect(fallback.mode).toBe("massing");
    expect(
      fallback.near?.batches.some((b) =>
        b.features.some((f) => f.key.includes("/entrance/")),
      ),
    ).toBe(true);
  }
});
test("irregular lots, repeated range cuts and courts preserve ground area", () => {
  for (const ring of [
    [
      [0, 0],
      [8, 0],
      [7, 4],
      [5, 7],
      [-1, 5],
    ],
    [
      [0, 0],
      [12, 0],
      [12, 9],
      [8, 9],
      [8, 4],
      [4, 4],
      [4, 9],
      [0, 9],
    ],
    [
      [0, 0],
      [8, 0],
      [8, 3],
      [5, 3],
      [5, 5],
      [3, 5],
      [3, 8],
      [0, 8],
    ],
  ] as Point[][]) {
    const s = site(ring, 3, 1);
    const p = planned(
      rules({
        ...plain,
        layout: "ranges",
        ranges: { rearStoreys: 1, rearHeight: 2.5 },
      }),
      s,
    );
    expect(
      p.ranges.reduce((sum, r) => sum + area(at(r.floors, 0).ring), 0),
    ).toBeCloseTo(area(ring));
    const single = planned(rules(plain), s);
    expect(
      at(single.ranges, 0).roof.faces.reduce(
        (sum, face) => sum + area(face),
        0,
      ),
    ).toBeCloseTo(area(ring));
    const fallback = generateBuilding(rules(), s);
    expect(
      fallback.near?.batches.find((b) => b.surface === "tile")?.indices.length,
    ).toBe(3 * (ring.length - 2));
  }
  const s = site(box(4, 4), 3, 1);
  s.courts = [
    [
      [4, 0],
      [6, 0],
      [6, 2],
      [4, 2],
    ],
  ];
  expect(generateBuilding(rules(plain), s).mode).toBe("planned");
  s.courts = [box(2, 2)];
  expect(generateBuilding(rules(plain), s).mode).toBe("omitted");
  s.ring = [
    [0, 0],
    [4, 3],
    [0, 4],
    [3, 0],
  ];
  expect(generateBuilding(rules(plain), s).diagnostics[0]?.reason).toBe(
    "Invalid footprint",
  );
});
test("an inward roof keeps the rim level and the opening clear", () => {
  const p = planned(
    rules({
      ...plain,
      roof: {
        family: "inward",
        surface: "tile",
        opening: [0.5, 0.5],
        pitch: 45,
        thickness: 0.1,
      },
    }),
    site(box(10, 20), 5.5, 1),
  );
  const { roof } = at(p.ranges, 0);
  expect(roof.rise).toBeCloseTo(2.5);
  expect(roofHeight(roof, [2.5, 5])).toBeCloseTo(3);
  expect(roofHeight(roof, [0, 0])).toBeCloseTo(5.5);
  expect(roof.faces.reduce((n, f) => n + area(f), 0)).toBeCloseTo(150);
});
test("inference ranks nominal heights but honours an actual breach", () => {
  const s = site(box(6, 7), 8, 3);
  s.permitted = [1, 2];
  const c = rules({ ...plain, when: { party: "any" } }, plain);
  expect(planned(c, s).count).toBe(3);
  s.storeys = undefined;
  expect(planned(c, s).count).toBe(2);
  s.permitted = [3, 2];
  expect(generateBuilding(c, s).mode).toBe("massing");
  s.permitted = [1, 4];
  s.height = 7.5;
  expect(planned(c, s).count).toBe(2);
});
test("construction and ruins close to terrain with the wall material", () => {
  const s = site(box(6, 7), 1, 1);
  s.terrain = [9, 10, 8, 9];
  s.floor = 10;
  for (const stage of ["unstarted", "removed"] as const)
    expect(generateBuilding(rules(plain), { ...s, stage }).mode).toBe(
      "omitted",
    );
  for (const stage of ["construction", "ruin"] as const) {
    const result = generateBuilding(rules(plain), { ...s, stage });
    expect(result.near).toBe(result.middle);
    expect(result.near?.materials).toEqual(["oak"]);
    const zs =
      result.near?.batches[0]?.position.filter((_, i) => i % 3 === 2) ?? [];
    expect(Math.min(...zs)).toBe(-2);
    expect(Math.max(...zs)).toBe(1);
  }
  s.roof = "thatch";
  s.entrances = [{ stop: stair.stop }];
  expect(generateBuilding(rules(plain), s).near?.materials).toContain("straw");
});
test("named rows draw the same buildings as rows written out", () => {
  const windows: Row = { ...row, storey: "upper", spacing: [1, 2], sill: 1 };
  const door: Row = { ...row, spacing: [2, 3], shop: true };
  const lists = { ground: [door], front: [{ ...door, sill: 1 }, windows] };
  const flat = (rows: NamedRule["rows"], library?: Catalogue["library"]) => {
    const plan: NamedRule = { ...plain, rows };
    const grades = [{ weight: 1, plan }];
    return { ...catalogue({ house: [{ grades }] }), library };
  };
  const named = flat(["ground", windows, "front", "ground"], { rows: lists });
  const written = flat([door, windows, { ...door, sill: 1 }, windows, door]);
  // In a package every row is an object of its own.
  written.buildings = JSON.parse(JSON.stringify(written.buildings));
  for (let seed = 0; seed < 8; seed++) {
    const s = { ...site(box(9, 8), 6, 2), seed };
    const p = planned(named, s);
    expect(p.openings.length).toBeGreaterThan(4);
    expect(p).toEqual(planned(written, s));
  }
});
test("an unknown row list is reported with each place that names it", () => {
  const c = catalogue({
    house: [
      { ...plain, rows: [row, "constructor"] },
      { grades: [{ weight: 1, plan: { ...plain, rows: ["shops"] } }] },
    ],
  });
  const message =
    'Unknown row lists: "constructor" at /house/0/rows/1, "shops" at /house/1/grades/0/plan/rows/0';
  expect(() => generateBuilding(c, site(box(6, 7), 3, 1))).toThrow(message);
  c.library = undefined;
  expect(() => generateBuilding(c, site(box(6, 7), 3, 1))).toThrow(message);
});
test("changes to a catalogue after its first use take effect", () => {
  const s = site(box(9, 8), 3, 1);
  const c = catalogue({ house: [{ ...plain, rows: ["shops"] }] });
  c.library = { rows: { shops: [row] } };
  const count = planned(c, s).openings.length;
  expect(count).toBeGreaterThan(0);
  c.limits = { ...c.limits, near: 1 };
  expect(generateBuilding(c, s).mode).toBe("massing");
  c.limits = manifest.limits;
  const { surfaces } = c.materials;
  const pine = surfaces.oak ?? {};
  c.materials = { ...c.materials, surfaces: { ...surfaces, pine } };
  c.parts = { ...c.parts, window: part("pine") };
  expect(planned(c, s).near.instances[0]?.mesh.bindings).toEqual({
    wood: "pine",
  });
  c.library = { rows: { shops: [{ ...row, edge: "court" }] } };
  expect(planned(c, s).openings).toHaveLength(0);
  c.buildings = { house: [{ ...plain, rows: [row, "shops"] }] };
  expect(planned(c, s).openings).toHaveLength(count);
});
test("a name added to a catalogue already used without any is resolved", () => {
  const s = site(box(9, 8), 3, 1);
  const rule: NamedRule = { ...plain, rows: [] };
  const c = catalogue({});
  c.buildings = { house: [rule] };
  c.library = { rows: { shops: [row] } };
  expect(planned(c, s).openings).toHaveLength(0);
  rule.rows = ["shops"];
  expect(planned(c, s).openings.length).toBeGreaterThan(0);
});
test("fixed surrounds determine the width of centred fillings", () => {
  const s = site(box(5, 6), 3, 1);
  const c = rules({ ...plain, rows: [{ ...row, surround: "frame" }] });
  c.parts.frame = { ...part("oak"), stretch: ["y"] };
  const p = planned(c, s);
  expect(p.openings.map((o) => [o.width, o.centre])).toEqual([
    [1, 1.375],
    [1, 3.625],
  ]);
  c.parts.frame.stretch = [];
  expect(generateBuilding(c, s).mode).toBe("massing");
});
test("budget failure tries the next candidate and records both drawings", () => {
  const s = site(box(6, 7), 3, 1);
  const expensive: Rule = {
    ...plain,
    rows: [row],
    limits: { near: 1, middle: 1 },
  };
  const result = generateBuilding(rules(expensive, plain), s);
  expect(result.plan?.ruleIndex).toBe(1);
  expect(result.diagnostics[0]?.counts?.near.triangles).toBeGreaterThan(50);
  expect(result.diagnostics[0]?.counts?.middle.triangles).toBeGreaterThan(10);
  expect(result.diagnostics[0]?.feature).toContain("test/");
  const reduced = planned(
    rules({ ...expensive, limits: { near: 40 }, reductions: ["flat-parts"] }),
    s,
  );
  expect(reduced.near.reductions).toEqual(["flat-parts"]);
  expect(reduced.middle.reductions).toEqual([]);
});
test("explicit shop assignments precede identifier order and state maps never chain", () => {
  const s = site(box(10, 8), 3, 1);
  s.establishments = [
    { id: "b", kind: "baker" },
    { id: "a", kind: "baker" },
    { id: "c", kind: "baker", frontage: { edge: 0, bay: 0 } },
  ];
  s.vacant = s.derelict = s.fire = true;
  const c = rules({
    ...plain,
    rows: [{ ...row, shop: true }],
    fittings: { baker: [{ at: "shop", part: "counter", offset: [0, 1, 0.3] }] },
    states: {
      vacant: { window: "closed", closed: "absent" },
      derelict: { oak: "grey", grey: "black" },
      fire: [{ at: "roof", part: "flame" }],
    },
  });
  for (const id of ["counter", "closed", "flame"]) c.parts[id] = part("oak");
  c.materials.surfaces.grey = c.materials.surfaces
    .oak as Catalogue["materials"]["surfaces"][string];
  const p = planned(c, s);
  expect(p.openings.map((o) => o.establishment)).toEqual([
    "c",
    "a",
    "b",
    undefined,
    undefined,
  ]);
  expect(p.parts.filter((a) => a.id === "counter")).toHaveLength(3);
  expect(p.parts.filter((a) => a.id === "closed")).toHaveLength(5);
  expect(p.parts.at(-1)?.id).toBe("flame");
  expect(p.near.materials).toEqual(["grey", "tile"]);
});

test("roof placements follow the finished surface and flash across the ridge", () => {
  const c = rules({
    ...plain,
    roof: { family: "gable", ridge: "front", pitch: 45, surface: "tile" },
    placements: [
      { at: "ridge", part: "stack", spacing: 3 },
      { at: "eave", edge: "principal", part: "window", spacing: 2 },
    ],
  });
  c.parts.stack = {
    ...part("oak"),
    clearance: [
      [-0.3, -0.5, -0.25],
      [0.3, 1, 0.25],
    ],
  };
  const p = planned(c, site(box(9, 6), 6, 1));
  const stacks = p.parts.filter((p) => p.id === "stack");
  expect(stacks.map((s) => s.position[0])).toEqual([1.5, 4.5, 7.5]);
  for (const s of stacks) {
    expect(s.position[2]).toBeCloseTo(6);
    expect(s.flashing).toHaveLength(6);
    expect(Math.min(...(s.flashing ?? []).map((p) => p[2]))).toBeCloseTo(5.75);
  }
  expect(p.parts.filter((p) => p.role === "eave")).toHaveLength(5);
});
test("a party end remains flush and overhangs respect street limits", () => {
  const s = site(box(12, 6), 7, 1);
  s.shared = [{ edge: 1, start: 0, end: 6 }];
  s.projections = [
    { edge: 0, start: 0, end: 12, distance: [0.2, 0.4], above: 2 },
  ];
  const p = planned(
    rules({
      ...plain,
      roof: {
        family: "hip",
        pitch: 45,
        hipFraction: 0.25,
        overhang: 0.5,
        surface: "tile",
      },
    }),
    s,
  );
  const { roof } = at(p.ranges, 0);
  expect(roof.hips[0]).toBeCloseTo(1.55);
  expect(roof.hips[1]).toBe(0);
  expect(at(roof.ring, 0)[1]).toBeCloseTo(-0.2);
  expect(roof.rise + roof.eaves).toBeCloseTo(7);
});
/** A roof 0.1 m thick with boards and a soffit, on a site that may overhang on every side. */
function boarded(ring: Point[], height: number, roof: Partial<Rule["roof"]>) {
  const s = site(ring, height, 1);
  s.projections = ring.map((_, edge) => ({
    edge,
    start: 0,
    end: 50,
    distance: [1, 1],
    above: 0,
  }));
  const c = rules({
    ...plain,
    roof: {
      family: "gable",
      surface: "tile",
      thickness: 0.1,
      overhang: 0.5,
      soffit: "lining",
      edge: { surface: "board" },
      ...roof,
    },
    states: { derelict: { board: "grey", lining: "moss" } },
  });
  for (const [i, id] of ["board", "lining", "grey", "moss"].entries())
    c.materials.surfaces[id] = { repeat: [i + 1, 2] };
  return { c, s };
}
/** The corners of each strip or underside in a surface, with UVs in metres. */
function pieces(d: Drawing, surface: string, repeat: Point) {
  const batch = d.batches.find((b) => b.surface === surface);
  return (batch?.features ?? []).map(({ start, count }) =>
    [...new Set(batch?.indices.slice(start, start + count))].map((i) => ({
      p: batch?.position.slice(3 * i, 3 * i + 3) as [number, number, number],
      uv: [0, 1].map((k) => (batch?.uv[2 * i + k] ?? 0) * at(repeat, k)),
    })),
  );
}
test("roof edges are gables or eaves on every family and on skewed lots", () => {
  const skewed: Point[] = [
    [0, 0],
    [6, 0.6],
    [7, 10],
    [0.5, 9],
  ];
  const pitched = { pitch: 45 };
  const inward = { ...pitched, opening: [0.5, 0.5] as Point };
  for (const [ring, height, roof, gables, eaves] of [
    [box(6, 10), 6.5, pitched, 2, 2],
    [skewed, 7, { pitch: [20, 60] as Point }, 2, 2],
    [box(6, 10), 6.5, { ...pitched, family: "hip", hipFraction: 0.5 }, 0, 4],
    [box(6, 4), 8, { ...pitched, family: "lean-to", ridge: "front" }, 2, 2],
    [box(6, 10), 3, { family: "flat" }, 0, 4],
    [box(6, 10), 5, { ...inward, family: "inward" }, 0, 4],
  ] as const) {
    const count = (kind?: "gable" | "eave") => {
      const { c, s } = boarded(ring as Point[], height, {
        ...roof,
        edge: { surface: "board", at: kind },
      } as Partial<Rule["roof"]>);
      return at(planned(c, s).ranges, 0).roof.boards?.length;
    };
    expect([count("gable"), count("eave"), count()]).toEqual([
      gables,
      eaves,
      gables + eaves,
    ]);
  }
});
test("boards and soffits follow the slope in metres and take state substitutions", () => {
  const { c, s } = boarded(box(6, 10), 6.5, {
    pitch: 45,
    edge: { surface: "board", at: "gable", drop: 0.05 },
  });
  const strip = Math.hypot(3.5, 3.5);
  const depth = 0.15 / Math.SQRT2;
  for (const [derelict, board, lining] of [
    [false, "board", "lining"],
    [true, "grey", "moss"],
  ] as const) {
    s.derelict = derelict;
    const { near } = planned(c, s);
    expect(near.materials).toEqual(["oak", "tile", lining, board]);
    const boards = pieces(near, board, [derelict ? 3 : 1, 2]);
    expect(boards).toHaveLength(4);
    const linings = pieces(near, lining, [derelict ? 4 : 2, 2]);
    expect(linings).toHaveLength(2);
    // Distances between corners on the surface match those between their UVs.
    for (const piece of [...boards, ...linings])
      for (const { p, uv } of piece) {
        const [q] = piece;
        if (!q) throw new Error("Empty piece");
        expect(Math.hypot(...uv.map((v, i) => v - at(q.uv, i)))).toBeCloseTo(
          Math.hypot(...p.map((v, i) => v - at(q.p, i))),
        );
      }
    for (const piece of boards) {
      // The foot is sawn off level with the underside at the eaves, 2.9 m up.
      expect(piece).toHaveLength(5);
      const heights = piece.map(({ p }) => p[2]).sort((a, b) => a - b);
      expect(heights[0]).toBeCloseTo(2.9);
      expect(heights[1]).toBeCloseTo(2.9);
      const us = piece.map(({ uv }) => at(uv, 0));
      const top = piece.filter(({ uv }) => Math.abs(at(uv, 1) - depth) < 1e-4);
      expect(top).toHaveLength(2);
      const [p, q] = top.map(({ uv }) => at(uv, 0));
      expect(Math.abs((p ?? 0) - (q ?? 0))).toBeCloseTo(strip);
      expect(Math.min(...us)).toBeGreaterThanOrEqual(0);
    }
  }
});
/** Corners that two pieces share must have the same UV in both. Returns how many do. */
function joined(all: ReturnType<typeof pieces>) {
  let count = 0;
  for (const [i, piece] of all.entries())
    for (const other of all.slice(i + 1))
      for (const v of piece)
        for (const w of other) {
          if (Math.hypot(...v.p.map((x, k) => x - at(w.p, k))) > 1e-5) continue;
          count++;
          for (const k of [0, 1])
            expect(at(v.uv, k)).toBeCloseTo(at(w.uv, k), 3);
        }
  return count;
}
test("textures run on across the pieces of a soffit and of a board", () => {
  const bend: Point[] = [
    [0, 0],
    [12, 0],
    [12, 5],
    [5, 5],
    [5, 9],
    [0, 9],
  ];
  for (const [roof, height] of [
    [{ family: "flat" }, 3],
    [{ pitch: 30 }, 5.9],
  ] as const) {
    const { c, s } = boarded(bend, height, roof);
    const { near } = planned(c, s);
    const linings = pieces(near, "lining", [2, 2]);
    const planes = new Map<string, typeof linings>();
    for (const [i, piece] of linings.entries()) {
      const batch = near.batches.find((b) => b.surface === "lining");
      const n = batch?.indices[batch.features[i]?.start ?? 0] ?? 0;
      const key = [0, 1, 2]
        .map((k) => Math.round(1000 * (batch?.normal[3 * n + k] ?? 0)))
        .join();
      planes.set(key, [...(planes.get(key) ?? []), piece]);
    }
    expect(planes.size).toBe("pitch" in roof ? 2 : 1);
    let shared = 0;
    for (const plane of planes.values()) shared += joined(plane);
    expect(shared).toBeGreaterThan(3);
  }
  // The hipped ends of a skewed lot cross from the hip to a main slope.
  const { c, s } = boarded(
    [
      [0, 0],
      [6, 1.5],
      [7, 11],
      [0.5, 9],
    ],
    7,
    { family: "hip", hipFraction: 0.5, pitch: [20, 60] },
  );
  const p = planned(c, s);
  const boards = at(p.ranges, 0).roof.boards ?? [];
  const strips = pieces(p.near, "board", [1, 2]);
  expect(strips.length).toBeGreaterThan(boards.length);
  let shared = 0;
  for (const { a, b } of boards) {
    const along = strips.filter((strip) =>
      strip.every(({ p }) => on(a, b, [p[0], p[1]])),
    );
    // Pieces of different slopes can meet only along the bottom of the board.
    shared += joined(
      along.map((strip) => strip.filter(({ uv }) => at(uv, 1) < 1e-4)),
    );
  }
  expect(shared).toBe(strips.length - boards.length);
});
test("a finish reaches every surface and part, then the states of the structure apply", () => {
  const { c, s } = boarded(box(6, 10), 6.5, {
    pitch: 45,
    surface: "slot",
    soffit: "slot",
    edge: { surface: "slot" },
  });
  const [house] = c.buildings.house as [Rule];
  house.storeys = [{ support: "wall", surface: "slot", height: [2, 4] }];
  house.rows = [row];
  house.finishes = [{ finish: "limed" }];
  house.states = { vacant: { glazed: "shut" }, derelict: { board: "grey" } };
  c.library = {
    finishes: {
      limed: {
        surfaces: { slot: "board", board: "lining" },
        parts: { window: "glazed", glazed: "window" },
      },
    },
  };
  for (const id of ["window", "glazed", "shut"]) c.parts[id] = part("slot");
  // Only the materials that are drawn count.
  c.limits = { ...c.limits, materials: 1 };
  const board = c.materials.surfaces.board;
  if (!board) throw new Error("Missing surface");
  board.regions = { panel: { origin: [0, 0], size: [128, 128] } };
  board.baseColour = { width: 256, height: 256 };
  c.materials.surfaces.grey = { ...board, repeat: [3, 3] };
  const fresh = planned(c, s);
  expect(fresh.finish).toBe("limed");
  expect(fresh.near.materials).toEqual(["board"]);
  expect(fresh.near.instances[0]?.mesh.bindings).toEqual({ wood: "board" });
  expect(new Set(fresh.parts.map((p) => p.id))).toEqual(new Set(["glazed"]));
  // The town's factors reach the choice.
  c.library.finishes = { ...c.library.finishes, bare: {} };
  house.finishes.push({ finish: "bare", weight: 9 });
  for (const [limed, bare] of [
    [100, 0],
    [0, 100],
  ] as const) {
    const { diagnostics, plan } = generateBuilding(c, s, { limed, bare });
    const finish = plan?.finish ?? diagnostics[0]?.finish;
    expect(finish).toBe(limed ? "limed" : "bare");
  }
  house.finishes.pop();
  s.vacant = s.derelict = true;
  const old = planned(c, s);
  expect(old.near.materials).toEqual(["grey"]);
  expect(old.middle.materials).toEqual(["grey"]);
  expect(new Set(old.parts.map((p) => p.id))).toEqual(new Set(["shut"]));
  // Finished slopes take the scale of the surface they are drawn in.
  const slope = (d: Drawing) => {
    const batch = at(d.batches, 0);
    const f = batch.features.find((f) => f.key.includes("/roof/"));
    const vs = batch.indices.slice(f?.start, (f?.start ?? 0) + (f?.count ?? 0));
    const us = vs.map((i) => batch.uv[2 * i] ?? 0);
    return Math.max(...us) - Math.min(...us);
  };
  expect(slope(fresh.near) / slope(old.near)).toBeCloseTo(3);
  c.library = { finishes: {} };
  expect(() => generateBuilding(c, s)).toThrow('Unknown finish "limed"');
});
test("a board loses its drop rather than fail clearance, and a flush side has none", () => {
  const { c, s } = boarded(box(6, 10), 6.5, {
    pitch: 45,
    edge: { surface: "board", drop: 0.3 },
  });
  s.shared = [{ edge: 2, start: 0, end: 6 }];
  // The eaves are at 3 m and the bottom of the dropped boards at 2.6 m.
  const above = [2.6, 2.7, 0, 0];
  for (const [i, p] of (s.projections ?? []).entries()) p.above = at(above, i);
  const { roof } = at(planned(c, s).ranges, 0);
  expect(roof.boards?.map((b) => b.drop)).toEqual([0.3, 0, 0.3]);
  expect(at(roof.ring, 2)[1]).toBeCloseTo(10);
  // The outer edge of an inward roof is above its rim.
  const court = boarded(box(6, 10), 4.75, {
    family: "inward",
    pitch: 45,
    opening: [0.5, 0.5],
    edge: { surface: "board", drop: 0.3 },
  });
  for (const p of court.s.projections ?? []) p.above = 2.7;
  const outer = at(planned(court.c, court.s).ranges, 0).roof;
  expect(outer.eaves).toBeCloseTo(3);
  expect(outer.boards?.map((b) => b.drop)).toEqual([0.3, 0.3, 0.3, 0.3]);
});
test("an undrainable lean-to and an excessive rise fail without moving the floor", () => {
  const s = site(box(6, 8), 5, 1);
  s.shared = [
    { edge: 0, start: 0, end: 6 },
    { edge: 2, start: 0, end: 6 },
  ];
  const c = rules(
    {
      ...plain,
      roof: { family: "lean-to", ridge: "short", pitch: 15, surface: "tile" },
    },
    {
      ...plain,
      roof: { family: "gable", maximumRise: 1, pitch: 45, surface: "tile" },
    },
  );
  expect(generateBuilding(c, s).diagnostics.map((d) => d.reason)).toEqual([
    "Lean-to cannot drain",
    "Roof exceeds maximum rise",
  ]);
});
test("only explicitly shared openings with known clearance are eligible", () => {
  const s = site(box(8, 6), 6, 2);
  s.shared = [{ edge: 0, start: 0, end: 8 }];
  const c = rules({
    ...plain,
    storeys: [{ ...at(plain.storeys, 0), height: 3 }],
    rows: [{ ...row, storey: "upper", edge: "shared", clearance: 1, sill: 1 }],
  });
  c.parts.window = {
    ...part("oak"),
    clearance: [
      [-0.5, 0, -0.1],
      [0.5, 1, 0],
    ],
  };
  expect(planned(c, s).openings).toHaveLength(0);
  at(s.shared, 0).top = 3;
  expect(planned(c, s).openings).toHaveLength(4);
  at(s.shared, 0).top = 3.1;
  expect(planned(c, s).openings).toHaveLength(0);
});
test("a pair of arched lights aligns with each bay below", () => {
  const c = rules({
    ...plain,
    storeys: [{ ...at(plain.storeys, 0), height: 3 }],
    rows: [
      { ...row, spacing: 4 },
      { ...row, storey: "upper", shape: "round", align: "pairs", pier: 0.2 },
    ],
    reductions: ["facets"],
    limits: { middle: 150 },
  });
  const p = planned(c, site(box(8, 8), 6, 2));
  expect(p.openings.filter((o) => o.level === 2).map((o) => o.centre)).toEqual([
    1.3125, 2.9375, 5.0625, 6.6875,
  ]);
  expect(p.middle.reductions).toEqual(["facets"]);
});
test("gallery supports need clearance and two entrances cannot occupy the same wall space", () => {
  const c = catalogue(rome),
    s = site(box(17, 12), 14, 4, "brick", "insula");
  s.entrances = [stair, stair];
  expect(generateBuilding(c, s).diagnostics[0]?.reason).toContain(
    "Conflicting",
  );
  s.entrances = [stair];
  s.projections = [
    { edge: 0, start: 0, end: 17, distance: [2, 2], above: 0, ground: 0.4 },
  ];
  expect(generateBuilding(c, s).diagnostics[0]?.reason).toContain("Gallery");
});
test("large city coordinates are rebased before conversion to float", () => {
  const s = site(box(6, 8), 3, 1);
  s.floor = 42;
  const c = rules(plain);
  const local = planned(c, s);
  s.ring = s.ring.map(([x, y]) => [x + 1e8, y - 1e8]);
  const far = planned(c, s);
  expect(far.near.origin).toEqual([1e8, -1e8, 42]);
  expect(far.near.batches).toEqual(local.near.batches);
});

test("wall placements share opening bays and respect edge and storey filters", () => {
  const c = rules({
    ...plain,
    rows: [row],
    placements: [
      {
        at: "bay",
        edge: "street",
        storey: 1,
        part: "sign",
        offset: [0, 2.1, 0],
      },
      { at: "opening", edge: "street", part: "sign" },
      { at: "ground", part: "sign" },
      { at: "storey", storey: "upper", part: "sign" },
    ],
  });
  c.parts.sign = part("oak");
  const s = site(box(8, 6), 6, 2);
  const p = planned(c, s);
  const positions = (role: string) =>
    p.parts
      .filter((a) => a.id === "sign" && a.role === role)
      .map((a) => a.position);
  expect(positions("bay").map((a) => a[0])).toEqual(
    p.openings.map((o) => o.centre),
  );
  expect(positions("opening")).toHaveLength(4);
  expect(positions("ground")).toEqual([[4, 3, 0]]);
  expect(positions("storey")).toHaveLength(1);
  expect(positions("storey")[0]?.[2]).toBe(
    at(at(p.ranges, 0).floors, 0).height,
  );
});

test("an off-centre court door follows the surveyed path at both levels", () => {
  const s = site(box(6, 8), 12, 3);
  s.courtFaces = [{ edge: 2, start: 0, end: 6 }];
  s.projections?.push({
    edge: 2,
    start: 0,
    end: 6,
    distance: [2, 2],
    above: 0,
  });
  s.courtDoor = [4.5, 8];
  const c = catalogue(france);
  const rule = at(c.buildings.house ?? [], 0) as Rule;
  rule.rows = [
    {
      edge: "court",
      storey: 1,
      spacing: 6,
      pier: 0.35,
      sill: 0,
      head: 2,
      shape: "flat",
      part: "window",
    },
  ];
  const p = planned(c, s);
  expect(p.openings).toHaveLength(1);
  expect(at(p.openings, 0)).toMatchObject({ edge: 2, centre: 1.5 });
  // Windows can precede the required door in the catalogue.
  rule.rows.unshift({ ...at(rule.rows, 0), sill: 1, spacing: 3 });
  const [door, ...windows] = planned(c, s).openings;
  if (!door) throw Error("Expected court door");
  expect(door.centre).toBeCloseTo(1.5);
  expect(windows.length).toBeGreaterThan(0);
  for (const w of windows)
    expect(Math.abs(w.centre - door.centre)).toBeGreaterThanOrEqual(
      (w.width + door.width) / 2 + 0.35 - 1e-6,
    );
  s.courtDoor = [5.9, 8];
  expect(
    generateBuilding(c, s).diagnostics.some(
      (d) => d.reason === "Court door does not fit",
    ),
  ).toBe(true);
  s.courtDoorOptional = true;
  const fallback = planned(c, s);
  expect(fallback.openings.length).toBeGreaterThan(0);
  expect(fallback).toHaveProperty("courtDoorOmitted", true);
  // A type without court doors ignores an optional one.
  rule.rows = rule.rows.filter((r) => r.sill);
  expect(planned(c, s).openings.every((o) => o.row.sill === 1)).toBe(true);
});

test("a side door leaves the yard on the rear wall", () => {
  const s = site(box(6, 8), 12, 3);
  const rear = { edge: 2, start: 0, end: 6 },
    side = { edge: 1, start: 0, end: 8 };
  s.projections?.push(
    { ...rear, distance: [8, 8], above: 0 },
    { ...side, distance: [1.5, 1.5], above: 0 },
  );
  s.courtFaces = [rear, { ...side, doorOnly: true }];
  s.courtDoor = [6, 4];
  const c = catalogue(france);
  const rule = at(c.buildings.house ?? [], 0) as Rule;
  rule.rows = [
    {
      edge: "court",
      storey: 1,
      spacing: 6,
      pier: 0.35,
      sill: 0,
      head: 2,
      shape: "flat",
      part: "window",
    },
  ];
  rule.placements = [{ at: "edge", edge: "court", storey: 1, part: "yard" }];
  c.parts.yard = {
    ...at(Object.values(c.parts), 0),
    size: [5, 1, 7],
    stretch: [],
    clearance: [
      [-2.5, 0, 0],
      [2.5, 1, 7],
    ],
  };
  const p = planned(c, s);
  expect(p.openings.map((o) => o.edge)).toEqual([1]);
  expect(p.parts.filter((a) => a.id === "yard").map((a) => a.edge)).toEqual([
    2,
  ]);
});
test("the top of a plain block is like its walls only if it has no roof", () => {
  const c = catalogue({});
  for (const [roof, stage, surfaces] of [
    ["", undefined, ["stone"]],
    ["thatch", undefined, ["stone", "straw"]],
    ["slate", undefined, ["stone", "tile"]],
    ["thatch", "ruin", ["stone"]],
  ] as const) {
    const s = { ...site(box(6, 4), 6, 1, "stone"), roof, stage };
    const { mode, near, middle } = generateBuilding(c, s);
    expect(mode).toBe("massing");
    expect(middle).toBe(near);
    const used = near?.batches.map((b) => b.surface).sort();
    expect(used, `${roof} ${stage}`).toEqual([...surfaces]);
    // The top is drawn at the full height whatever its surface is.
    const caps = near?.batches.flatMap(({ features, indices, position }) =>
      features
        .filter((f) => f.key.includes("/cap/"))
        .flatMap((f) => indices.slice(f.start, f.start + f.count))
        .map((i) => position[3 * i + 2]),
    );
    expect(new Set(caps)).toEqual(new Set([6]));
  }
});
