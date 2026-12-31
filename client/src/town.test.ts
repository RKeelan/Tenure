import { align } from "./align";
import { weavers } from "./towns/weavers";
import {
  area,
  at,
  cross,
  dot,
  edge,
  inside,
  left,
  length,
  move,
  on,
  overlap,
  sub,
  unit,
} from "./buildings/geometry";
import { bounds, distance, footprint, meet } from "./access";
import { banks } from "./ground";
import { corridor } from "./outdoors";
import { DirectionalLight, Vector3 } from "three";
import { followSun } from "./scene";
import { frenchTown } from "./towns/french";
import { selectDetail, selectIndices } from "./detail";
import { terrainStrip } from "./geometry";
import { test, expect } from "bun:test";
import { unknownFinishes } from "./buildings";
import type { Interval, Mesh, Part, Point, Site } from "./buildings";
import { project, type Fixture } from "./project";
import { locateWorks, type Finish, type Town, type Package } from "./town";
import { appendMesh, drawTown, empty, pool, river } from "./geometry";

function fixture(): Fixture {
  return {
    city: "town",
    reservations: [],
    seeds: { a: 37, b: 65 },
    layers: {
      "street-nodes": [
        { id: "west", at: [0, 0] },
        { id: "east", at: [200, 0] },
      ],
      "street-segments": [
        { id: "road", from: "west", to: "east", width: 60, works: ["paving"] },
      ],
      parcels: [
        {
          id: "left",
          ring: [
            [0, -210],
            [60, -210],
            [60, -30],
            [0, -30],
          ],
          frontage: [{ along: "road", side: "right", from: 0, to: 60 }],
        },
        {
          id: "right",
          ring: [
            [60, -210],
            [140, -210],
            [140, -30],
            [60, -30],
          ],
          frontage: [{ along: "road", side: "right", from: 60, to: 140 }],
        },
      ],
      structures: [
        {
          id: "a",
          parcel: "left",
          kind: "house",
          height: 920,
          footprint: [
            [0, -150],
            [60, -150],
            [60, -30],
            [0, -30],
          ],
          entrances: [{ along: "road", side: "right", offset: 20 }],
        },
        {
          id: "b",
          parcel: "right",
          kind: "house",
          height: 1150,
          footprint: [
            [60, -130],
            [140, -130],
            [140, -30],
            [60, -30],
          ],
        },
      ],
      fortifications: [
        {
          kind: "town-wall",
          id: "wall",
          width: 24,
          line: [
            [0, 300],
            [500, 300],
          ],
        },
        {
          kind: "gate",
          id: "gate",
          on: { along: "wall", offset: 200, side: "centre" },
        },
      ],
      water: [],
    },
  };
}

test("a north-facing row reverses the door distance and clips party walls to their overlap", () => {
  const town = project(fixture());
  const [a, b] = town.sites;
  expect(a?.seed).toBe(37);
  expect(a?.streets?.[0]).toMatchObject({
    edge: 2,
    end: 6,
    margins: [0, 6],
    paving: [0, 6],
  });
  expect(a?.entrances?.[0]).toEqual({
    stop: { segment: "road", side: "right", offset: 2 },
    match: { street: 0, distance: 4 },
  });
  expect(a?.shared).toEqual([{ edge: 1, start: 2, end: 12, top: 11.5 }]);
  expect(b?.shared).toEqual([{ edge: 3, start: 0, end: 10, top: 9.2 }]);
  expect(a?.projections?.[1]).toMatchObject({ edge: 0, distance: [6, 6] });
});

test("wells need clearance from neighbouring structures", () => {
  const f = fixture();
  f.layers.water = [{ id: "well", kind: "well", at: [30, -80] }];
  expect(() => project(f)).toThrow("Well well overlaps a");
  f.layers.water = [{ id: "well", kind: "well", at: [30, -180] }];
  expect(project(f).works.find((w) => w.id === "well")).toMatchObject({
    position: [3, -18, 0.02],
  });
});

test("a well fits in the recess of an L-shaped building", () => {
  const f = fixture();
  const building = at(f.layers.structures, 0);
  building.kind = "barn";
  building.footprint = [
    [0, -150],
    [20, -150],
    [20, -90],
    [60, -90],
    [60, -30],
    [0, -30],
  ];
  f.layers.water = [{ id: "spring", kind: "well", at: [40, -120] }];
  expect(project(f).works.some((w) => w.id === "spring")).toBe(true);
  f.layers.water = [{ id: "spring", kind: "well", at: [31, -120] }];
  expect(() => project(f)).toThrow("Well spring overlaps a");
});

test("the survey leaves a gap between curtain sections at each gate", () => {
  const f = fixture();
  const town = project(f);
  const wall = town.works.filter((w) => w.kind === "town-wall");
  expect(wall).toHaveLength(2);
  expect(wall[0]).toMatchObject({ axis: [1, 0], length: 14.14 });
  expect(wall[1]).toMatchObject({ position: [37.93, 30, 0] });
  expect(town.works.find((w) => w.kind === "gate")).toMatchObject({
    position: [20, 30, 0],
  });
});

const mesh: Mesh = {
  path: "part.glb",
  triangles: 1,
  colourScale: 2,
  bindings: { stone: "stone" },
  attributes: [],
};
function catalogue(): Package {
  return {
    id: "france",
    limits: { near: 100, middle: 100, materials: 2 },
    buildings: {},
    materials: { surfaces: {}, roof: {}, wall: {} },
    fallback: { wall: "stone", roof: "tile", ground: "grass" },
    parts: {
      arch: {
        size: [8, 7, 5.4],
        stretch: ["x", "z"],
        near: mesh,
        middle: mesh,
        clearance: [
          [0, 0, 0],
          [8, 7, 5.4],
        ],
      },
    },
    works: {
      bridge: {
        draw: { operation: "repeat", spacing: 8, maximum: 10, part: "arch" },
      },
    },
    landmarks: {
      models: {
        abbey: {
          revision: "one",
          near: mesh,
          middle: { ...mesh, path: "middle.glb" },
        },
      },
    },
  };
}

test("a dedicated bridge segment gives seven full bays between the two banks", () => {
  const f = fixture();
  f.layers["street-nodes"] = [
    { id: "south", at: [0, -340] },
    { id: "north", at: [0, 220] },
  ];
  f.layers["street-segments"] = [
    {
      id: "crossing",
      from: "south",
      to: "north",
      width: 54,
      works: ["bridge"],
    },
  ];
  f.layers.structures = [];
  f.layers.fortifications = [];
  const town = project(f);
  for (const level of ["near", "middle"] as const) {
    const { instances, failures } = drawTown(catalogue(), town, level);
    expect(failures).toEqual([]);
    expect(instances).toHaveLength(7);
    expect(instances[0]?.part).toEqual({
      position: [0, -30, 0.02],
      axis: [0, 1],
      scale: [1, 1, 1],
    });
    expect(instances.at(-1)?.part.position).toEqual([0, 18, 0.02]);
  }
});

test("a compound draws once, or releases all its members on a stale revision or missing range", () => {
  const sites: Site[] = project(fixture()).sites;
  const town: Town = {
    city: "town",
    ruleset: "france",
    works: [],
    sites,
    reservations: [
      {
        key: "abbey",
        owner: "a",
        revision: "one",
        position: [10, 20, 0],
        threshold: {
          id: "gate",
          stop: { along: "road", side: "left", offset: 220 },
          at: [10, 22, 0],
          out: [-1, 0],
          serves: ["a", "b"],
        },
        members: {
          church: { id: "a", area: 50, storeys: 1, floor: 0 },
          range: { id: "b", area: 40, storeys: 1, floor: 0 },
        },
      },
    ],
  };
  const pkg = catalogue();
  const result = locateWorks(pkg, town, "middle");
  expect(result.placements).toHaveLength(1);
  expect(result.placements[0]?.mesh.path).toBe("middle.glb");
  expect(result.reserved).toEqual(new Set(["a", "b"]));
  expect(
    locateWorks(pkg, { ...town, sites: sites.slice(1) }, "near").reserved.size,
  ).toBe(0);
  const model = pkg.landmarks.models.abbey;
  if (!model) throw Error("Missing test model");
  model.revision = "two";
  expect(locateWorks(pkg, town, "near").failures).toEqual(["a"]);
  expect(locateWorks(pkg, town, "near").reserved.size).toBe(0);
});

test("transforms use the glTF pivot with one colour restoration", () => {
  const out = empty();
  const b = {
    position: [1, 2, 3],
    normal: [0, 0, 1],
    index: [0],
    colour: [0.5, 0.75, 0.25],
    uv: [0, 1],
  };
  appendMesh(out, b, {
    part: { position: [8, 9, 5], axis: [0, 1], scale: [2, 3, 4] },
    mesh,
  });
  expect(out.position).toEqual([20, 11, -11]);
  expect(out.normal).toEqual([1, 0, 0]);
  expect(out.colour).toEqual([1, 1.5, 0.5]);
});

test("both banks reach the waterline and the river excludes the foam strip", () => {
  const water = empty(),
    ground = empty();
  river(water, ground, {
    ring: [
      [0, 0],
      [100, 0],
      [100, 56],
      [0, 56],
    ],
    level: -5.95,
  });
  expect(ground.position.filter((_, i) => i % 3 === 1).sort()).toEqual([
    -0.04, -0.04, -0.04, -0.04, -5.95, -5.95, -5.95, -5.95,
  ]);
  expect(ground.index).toHaveLength(12);
  expect(Math.max(...water.uv.filter((_, i) => i % 2))).toBeLessThan(0.75);
});

test("an unsurveyed river follows its centreline in either direction", () => {
  const f = fixture();
  f.layers.water = [
    {
      id: "stream",
      kind: "river",
      line: [
        [300, 100],
        [300, -200],
      ],
      width: 40,
    },
  ];
  const surface = project(f).works.find((w) => w.kind === "water");
  if (!surface || !("ring" in surface)) throw Error("Missing water");
  const water = empty(),
    ground = empty();
  river(water, ground, { ring: surface.ring, level: surface.height });
  expect(water.position.slice(0, 6)).toEqual([28, -1, -10, 28, -1, 20]);
  expect(water.position.slice(-6)).toEqual([32, -1, 20, 32, -1, -10]);
  expect(ground.position[3]).toBeLessThan(30);
});

test("an undressed town covers its lots with earth and lays nothing out on them", () => {
  const f = fixture();
  at(f.layers.structures, 0).kind = "market-hall";
  const dressed = project(f);
  const town = project({ ...f, undressed: true });
  expect(town.sites.map((s) => [s.id, s.ring])).toEqual(
    dressed.sites.map((s) => [s.id, s.ring]),
  );
  expect(town.parcels).toBeUndefined();
  expect(town.works.map((w) => [w.id, w.kind])).toEqual([
    ["road", "paving"],
    ["wall-0", "town-wall"],
    ["gate", "gate"],
    ["wall-2586", "town-wall"],
    ["left-ground", "earth"],
    ["right-ground", "earth"],
  ]);
  // The earth is above the ground and below the street.
  expect(town.works.at(-1)).toMatchObject({ height: -0.01 });
  expect(dressed.works.some((w) => w.kind === "market-place")).toBe(true);
});

test("a town names the kinds that can be plain blocks and the surfaces of works without a drawing", () => {
  const f = fixture();
  f.layers.fortifications = [];
  f.undressed = true;
  const ring: Point[] = [
    [20, 5],
    [25, 5],
    [25, 10],
    [20, 10],
  ];
  f.blocks = [{ id: "keep", kind: "tower", ring, height: 9 }];
  f.surfaces = { paving: "street" };
  const pkg = catalogue();
  for (const name of ["street", "stone", "tile", "ground", "earth"])
    pkg.materials.surfaces[name] = {} as Finish;
  const town = project(f);
  expect(town.plain).toEqual(["tower"]);
  expect(town.sites.at(-1)).toMatchObject({ id: "keep", roof: "", height: 9 });
  const surfaces = (t: Town) =>
    locateWorks(pkg, t, "near").covers.map((c) => c.surface);
  expect(surfaces(town)).toEqual(["street", "earth", "earth"]);
  // A drawing in the tileset comes first.
  pkg.works.paving = { draw: { operation: "cover", surface: "stone" } };
  expect(surfaces(town)[0]).toBe("stone");
  expect(drawTown(pkg, town, "near").failures).toEqual(["a", "b"]);
  f.plain = ["house"];
  expect(drawTown(pkg, project(f), "near").failures).toEqual([]);
  expect(project(fixture())).toMatchObject({
    ruleset: "high-medieval-france",
    plain: undefined,
  });
});

test("fallback drawings preserve world coordinates alongside paving and river surfaces", () => {
  const f = fixture();
  f.layers.fortifications = [];
  f.layers.water = [
    {
      id: "river",
      kind: "river",
      level: -5.95,
      line: [
        [-100, -620],
        [100, -620],
      ],
      width: 560,
    },
  ];
  const pkg = catalogue();
  for (const name of [
    "fence",
    "hurdle",
    "end-post",
    "gate-foot",
    "vegetables",
    "herbs",
    "beans",
    "hen",
    "water-tub",
    "laundry",
    "chopping-block",
    "woodshed",
  ])
    pkg.parts[name] = at(Object.values(pkg.parts), 0);
  pkg.works.paving = { draw: { operation: "cover", surface: "street" } };
  for (const name of ["street", "stone", "tile", "ground", "water", "earth"]) {
    pkg.materials.surfaces[name] = {
      colour: [1, 1, 1],
      roughness: 1,
      metalness: 0,
      emissive: [0, 0, 0],
      strength: 0,
      opacity: 1,
      cutoff: 0,
      alpha: "opaque",
      wrap: "repeat",
      repeat: [2, 2],
    };
  }
  const { buffers, failures } = drawTown(pkg, project(f), "near");
  expect(failures).toEqual(["a", "b"]);
  expect(buffers.get("street")?.index).toEqual([0, 1, 2, 0, 2, 3]);
  expect(buffers.get("street")?.uv.slice(0, 4)).toEqual([0, -1.5, 10, -1.5]);
  expect(buffers.get("water")?.position[1]).toBe(-5.95);
  const wall = buffers.get("stone");
  if (!wall) throw Error("Expected wall geometry");
  expect(Math.max(...wall.position.filter((_, i) => i % 3 === 0))).toBe(14);
  expect(Math.max(...wall.position.filter((_, i) => i % 3 === 2))).toBe(15);
  expect(Math.max(...wall.index)).toBeLessThan(wall.position.length / 3);
});

test("a rotated row retains door stops, rear clearances and party walls", () => {
  const f = fixture();
  const turn = ([x, y]: [number, number]): [number, number] => [-y, x];
  for (const s of f.layers.structures) s.footprint = s.footprint.map(turn);
  for (const lot of f.layers.parcels) lot.ring = lot.ring.map(turn);
  for (const n of f.layers["street-nodes"]) n.at = turn(n.at);
  const [a] = project(f).sites;
  expect(a?.streets?.[0]?.edge).toBe(2);
  expect(a?.entrances?.[0]?.match).toEqual({ street: 0, distance: 4 });
  expect(a?.shared).toEqual([{ edge: 1, start: 2, end: 12, top: 11.5 }]);
  expect(a?.courtFaces).toEqual([{ edge: 0, start: 0, end: 6 }]);
});

test("a corner lot keeps its second street and the shop's original bay", () => {
  const f = fixture(),
    lot = f.layers.parcels[0],
    house = f.layers.structures[0];
  if (!lot || !house) throw Error("Missing lot");
  f.layers["street-nodes"].push(
    { id: "start", at: [-30, -210] },
    { id: "end", at: [-30, 0] },
  );
  f.layers["street-segments"].push({
    id: "side",
    from: "start",
    to: "end",
    via: [
      [-30, -210],
      [-30, -160],
    ],
    width: 40,
  });
  lot.ring = [
    [-10, -210],
    [60, -210],
    [60, -30],
    [-10, -30],
  ];
  lot.frontage?.push({ along: "side", side: "right", from: 60, to: 180 });
  house.entrances?.push({ along: "side", side: "right", offset: 105 });
  f.layers.establishments = [
    {
      id: "bread",
      kind: "bakery",
      structure: house.id,
      frontage: { edge: 3, bay: 1 },
    },
  ];
  const a = project(f).sites[0];
  expect(a?.streets?.[1]).toMatchObject({
    edge: 3,
    piece: 1,
    margins: [1, 5],
    start: 0,
    end: 12,
  });
  expect(a?.entrances?.map((e) => e.match)).toEqual([
    { street: 0, distance: 4 },
    { street: 1, distance: 7.5 },
  ]);
  expect(a?.establishments).toEqual([
    { id: "bread", kind: "bakery", frontage: { edge: 3, bay: 1 } },
  ]);
});

test("the two tower doors follow the walks in either survey order", () => {
  const f = fixture();
  f.layers.fortifications = [
    {
      kind: "town-wall",
      id: "north",
      width: 24,
      line: [
        [0, 0],
        [0, 300],
      ],
    },
    {
      kind: "town-wall",
      id: "east",
      width: 24,
      line: [
        [0, 0],
        [300, 0],
      ],
    },
    { kind: "tower", id: "corner", at: [0, 0] },
    { kind: "tower", id: "straight", at: [0, 150] },
  ];
  for (let i = 0; i < 2; i++) {
    f.layers.fortifications.reverse();
    const town = project(f);
    expect(town.works.find((w) => w.id === "corner")).toMatchObject({
      axis: [0, 1],
      part: "corner-tower",
    });
    expect(town.works.find((w) => w.id === "straight")).toMatchObject({
      axis: [0, 1],
    });
  }
  const pkg = catalogue();
  const arch = pkg.parts.arch;
  if (!arch) throw Error("Missing part");
  pkg.parts["corner-tower"] = arch;
  const town = project(f);
  town.works = town.works.filter((w) => w.id === "corner");
  for (const level of ["near", "middle"] as const)
    expect(locateWorks(pkg, town, level).placements[0]?.part.axis).toEqual([
      0, 1,
    ]);
});

test("the rear path reaches a gate, with one fence along the shared edge", () => {
  const f = fixture();

  const town = project(f);
  expect(town.parcels?.[0]?.access).toEqual([
    [3, -15],
    [3, -21],
  ]);
  const parts = town.works.flatMap((w) => ("position" in w ? [w] : []));
  expect(parts.filter((p) => p.part === "gate-foot")).toHaveLength(2);
  const shared = parts.filter(
    (p) => p.part === "fence" && p.position[0] === 6 && p.axis[0] === 0,
  );
  expect(shared).toHaveLength(3);
  expect(
    shared.reduce((sum, p) => sum + 2 * (p.scale?.[0] ?? 0), 0),
  ).toBeCloseTo(5);
  f.layers.water.push({ id: "well", at: [60, -210], kind: "well" });
  const open = project(f);
  expect(open.parcels?.map((p) => p.use)).toEqual(["well court", "well court"]);
  expect(open.works.some((w) => "part" in w && w.part === "gate-foot")).toBe(
    false,
  );
});

test("the sun follows a pan without changing direction", () => {
  const sun = new DirectionalLight();
  for (const point of [new Vector3(0, 1, 2), new Vector3(340, 3, -225)]) {
    followSun(sun, point, 34);
    expect(sun.target.position.toArray()).toEqual(point.toArray());
    expect(sun.position.clone().sub(point).toArray()).toEqual([-130, 320, 190]);
    expect(sun.shadow.camera.right).toBe(48);
  }
});

test("neighbouring yards reach the same well along a clear lane", () => {
  const f = fixture();
  f.layers.water.push({ id: "spring", at: [30, -210], kind: "well" });
  const town = project(f);
  const routes = town.parcels?.flatMap((lot) => lot.routes ?? []);
  expect(routes?.map((r) => r.well)).toEqual(["spring", "spring"]);
  expect(routes?.[1]?.path).toEqual([
    [10, -13],
    [10, -19],
    [3, -19],
  ]);
  const apron = town.works.find((w) => "part" in w && w.part === "well-apron");
  expect(apron).toMatchObject({ axis: [1, 0] });
});

test("detail uses distance to the envelope and holds steady near the switch", () => {
  const box = { min: [0, 0, 0], max: [20, 20, 8], height: 8 } as const;
  const level = (d: number, prior?: "near" | "middle") =>
    selectDetail(
      { min: [...box.min], max: [...box.max], height: box.height },
      [-d, 1, 1],
      90,
      prior,
    );
  expect(level(1)).toBe("near");
  expect(level(20)).toBe("middle");
  expect(level(10, "near")).toBe("near");
  expect(level(10, "middle")).toBe("middle");
  expect(level(12, "near")).toBe("middle");
  expect(level(9, "middle")).toBe("near");
});

test("changing detail retains common surfaces and selects exactly one drawing per subject", () => {
  const source = new Uint16Array([0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
    output = source.slice();
  const spans = [
    { start: 1, end: 3, subject: 0, detail: "near" },
    { start: 3, end: 5, subject: 0, detail: "middle" },
    { start: 6, end: 8, subject: 1, detail: "middle" },
    { start: 8, end: 10, subject: 1, detail: "near" },
  ] as const;
  for (const level of ["near", "middle"] as const) {
    const n = selectIndices(source, output, [...spans], [level, "middle"]);
    expect(Array.from(output.slice(0, n))).toEqual(
      level === "near" ? [0, 1, 2, 5, 6, 7] : [0, 3, 4, 5, 6, 7],
    );
  }
});

test("sloping bank triangles join both profiles and face up", () => {
  const out = empty();
  terrainStrip(
    out,
    [
      [0, 0, -5],
      [0, 4, 0],
    ],
    [
      [5, 0, -5],
      [5, 4, 0],
    ],
    false,
  );
  expect(out.index).toHaveLength(6);
  expect(out.normal[1]).toBeCloseTo(4 / Math.hypot(4, 5));
  expect(out.position.slice(-3)).toEqual([5, 0, -4]);
});

test("the mill floor, both channel mouths and the passing river share the surveyed fall", () => {
  const f = fixture();
  at(f.layers.structures, 0).id = "mill";
  f.seeds.mill = 37;
  const town = project(frenchTown(f));
  const mill = at(town.sites, 0);
  const channels = town.works.flatMap((w) =>
    "part" in w && w.part === "channel" ? [w] : [],
  );
  const inlet = channels.find((c) => c.position[0] < 186),
    outlet = channels.at(-1);
  if (!inlet || !outlet) throw Error("Missing channels");
  expect(inlet.position[2]).toBeCloseTo(mill.floor + 0.67);
  expect(outlet.position[2]).toBeCloseTo(mill.floor + 0.07);
  for (const c of [inlet, outlet]) {
    const x = c.position[0] + (c === inlet ? -1 : 1) * (c.scale?.[0] ?? 0);
    const surfaces = town.terrain?.filter((s) => s.surface === "water");
    expect(
      surfaces?.some((s) =>
        [...s.a, ...s.b].some(
          ([a, y, z]) =>
            Math.abs(a - x) < 1e-6 && y === -38 && z === c.position[2],
        ),
      ),
    ).toBe(true);
  }
});

test("a single drawing contains both levels and keeps market visibility separate from detail", () => {
  const town: Town = {
    city: "town",
    ruleset: "france",
    sites: [],
    reservations: [],
    works: [
      {
        id: "stall",
        kind: "decoration",
        part: "arch",
        axis: [1, 0],
        position: [0, 0, 0],
        market: "fair",
      },
    ],
  };
  const { subjects, instances } = drawTown(catalogue(), town);
  expect(subjects).toHaveLength(1);
  expect(subjects[0]?.market).toBe("fair");
  expect(instances.map((i) => i.selection)).toEqual([
    { subject: 0, detail: "middle" },
    { subject: 0, detail: "near" },
  ]);
  const out = empty(),
    src = { ...empty(), position: [0, 0, 0], normal: [0, 1, 0], index: [0] };
  for (const item of instances) appendMesh(out, src, item);
  const indices = new Uint16Array(out.index),
    output = indices.slice();
  expect(selectIndices(indices, output, out.spans ?? [], [undefined])).toBe(0);
  expect(selectIndices(indices, output, out.spans ?? [], ["near"])).toBe(1);
  expect(output[0]).toBe(1);
});

test("a dwelling behind a street house cannot claim its door or frontage", () => {
  const f = fixture();
  const rear = f.layers.structures[1];
  if (!rear) throw Error("Missing structure");
  rear.parcel = "left";
  rear.footprint = [
    [0, -210],
    [60, -210],
    [60, -170],
    [0, -170],
  ];
  rear.entrances = [{ along: "road", side: "right", offset: 40 }];
  const [, b] = project(f).sites;
  expect(b?.streets).toEqual([]);
  expect(b?.entrances?.[0]?.match).toBeUndefined();
});

test("the survey supplies scenery and market groups independently of the town name", () => {
  const f = fixture();
  f.city = "french-market-town";
  const plain = project(f);
  expect(Object.keys(plain.views ?? {})).toEqual(["Overview"]);
  expect(plain.markets).toBeUndefined();
  expect(plain.terrain?.map((t) => t.surface)).toEqual(["ground"]);
  const french = project(frenchTown(f));
  expect(french.views?.Shopfront).toBeDefined();
  expect(french.markets?.map((m) => m.groups)).toEqual([
    ["weekly"],
    [],
    ["weekly", "fair"],
  ]);
  expect(french.works.some((w) => "market" in w && w.market === "fair")).toBe(
    true,
  );
});

test("two doors share a side gate and reach a well in a concave court", () => {
  const f = structuredClone(weavers);
  const parcel = at(f.layers.parcels, 0);
  // The bed centre misses the path but its edge and the fence obstruct it.
  parcel.points?.push({ kind: "beans", at: [-37, 85] });
  parcel.fences?.push([
    [-60, 90],
    [-30, 90],
  ]);
  const parts = catalogue().parts;
  parts.beans = {
    ...at(Object.values(parts), 0),
    clearance: [
      [-0.6, 0, -1],
      [0.6, 1, 1],
    ],
  };
  const t = project(f, parts);
  expect(t.views).toEqual(weavers.views);
  expect(t.markets).toBeUndefined();
  expect(t.sites.map((s) => s.courtDoor)).toEqual([
    [-16, 13],
    [-9, 13],
  ]);
  const routes = t.parcels?.[0]?.routes;
  expect(routes?.filter((r) => r.gate)).toHaveLength(2);
  expect(routes?.[0]?.well).toBe("spring");
  const items = t.works.flatMap((w) => ("part" in w ? [w] : []));
  expect(items.filter((w) => w.part === "gate-foot")).toHaveLength(1);
  const panels = items.filter((w) => w.part === "fence" && w.position[1] === 3);
  expect(panels).toHaveLength(2);
  for (const panel of panels) {
    expect(
      Math.abs(panel.position[0] + 4.5) - (panel.scale?.[0] ?? 1),
    ).toBeCloseTo(0.76);
  }
  expect(items.some((w) => w.part === "well-apron")).toBe(true);
  expect(items.some((w) => w.part === "beans")).toBe(false);
  expect(items.some((w) => w.part === "herbs")).toBe(true);
  expect(items.some((w) => w.part === "fence")).toBe(true);
  // The fence across the passage keeps only the ends beside the path.
  const ends = items.filter((w) => w.part === "fence" && w.position[1] === 9);
  expect(ends).toHaveLength(2);
  for (const w of ends)
    expect(Math.abs(w.position[0] + 4.5) - (w.scale?.[0] ?? 1)).toBeGreaterThan(
      0.7,
    );
});

test("a route must fit around buildings and reach the named well", () => {
  const f = structuredClone(weavers);
  const r = at(at(f.layers.parcels, 0).routes ?? [], 0);
  r.path = [
    [-160, 130],
    [-160, 100],
    [-170, 100],
    [-170, 190],
  ];
  expect(() => project(f)).toThrow("Path crosses building");
  r.path = [
    [-160, 130],
    [-160, 150],
  ];
  expect(() => project(f)).toThrow("Unreachable well");
  r.path = [
    [-160, 130],
    [-160, 190],
    [-190, 190],
  ];
  expect(() => project(f)).toThrow("Path crosses well");
});

test("the apron bench turns away from the approach to a well", () => {
  const f = structuredClone(weavers);
  const r = at(at(f.layers.parcels, 0).routes ?? [], 0);
  r.path = [
    [-160, 130],
    [-160, 170],
    [-190, 170],
  ];
  const [apron] = placed(project(f), "well-apron");
  expect(dot(apron?.axis ?? [0, 0], [0, 1])).toBeCloseTo(1);
});

test("the automatic path ends flush at a slanted rear boundary", () => {
  const f = fixture();
  at(f.layers.parcels, 0).ring[0] = [0, -230];
  const t = project(f);
  expect(t.parcels?.[0]?.routes?.[0]?.gate).toEqual([3, -22]);
});

test("a supplied establishment layer takes precedence over example trades", () => {
  const f = fixture();
  const a = at(f.layers.structures, 0);
  a.id = "block-1-1-1-building";
  f.seeds[a.id] = 37;
  expect(project(frenchTown(f)).sites[0]?.establishments?.[0]?.kind).toBe(
    "drapery",
  );
  f.layers.establishments = [];
  expect(project(frenchTown(f)).sites[0]?.establishments).toEqual([]);
});

function clearance(half: number, depth = half): Part {
  return {
    size: [1, 1, 1],
    stretch: ["x", "y", "z"],
    near: mesh,
    middle: mesh,
    clearance: [
      [-half, 0, -depth],
      [half, 1, depth],
    ],
  };
}
function placed(town: Town, ...names: string[]) {
  return town.works.flatMap((w) =>
    "position" in w && names.includes(w.part ?? "") ? [w] : [],
  );
}

// One lot south of the road, with its house at the front and its yard behind.
// Coordinates are in metres from the southwest corner of the yard.
function yard(
  width: number,
  depth: number,
  options: {
    rear?: Point[];
    wells?: Point[];
    buildings?: Point[][];
    fences?: [Point, Point][];
  } = {},
) {
  const f = fixture();
  const dm = ([x, y]: Point): Point => [
    Math.round(x * 10),
    Math.round((y - depth - 15) * 10),
  ];
  const lot = at(f.layers.parcels, 0),
    house = at(f.layers.structures, 0);
  const rear = options.rear ?? [
    [0, 0],
    [width, 0],
  ];
  lot.ring = [...rear.map(dm), [width * 10, -30], [0, -30]];
  lot.frontage = [
    { along: "road", side: "right", from: 0, to: Math.min(200, width * 10) },
  ];
  if (options.fences)
    lot.fences = options.fences.map(([a, b]) => [dm(a), dm(b)]);
  house.footprint = [
    dm([0, depth]),
    dm([width, depth]),
    [width * 10, -30],
    [0, -30],
  ];
  f.layers.parcels = [lot];
  f.layers.structures = [house];
  f.layers.fortifications = [];
  for (const [i, ring] of (options.buildings ?? []).entries()) {
    const id = `outbuilding-${i}`;
    f.seeds[id] = 5 + i;
    f.layers.structures.push({
      id,
      parcel: "left",
      kind: i ? "barn" : "house",
      height: 500,
      footprint: ring.map(dm),
    });
  }
  f.layers.water = (options.wells ?? []).map((p, i) => ({
    id: `well-${i}`,
    kind: "well",
    at: dm(p),
  }));
  // Convert the results back to the coordinates of the yard.
  const local = ([x, y]: Point): Point => [x, y + depth + 15];
  return { f, local };
}

const underfoot = new Set(["gate-foot", "well-apron"]);
const middle = (w: { position: number[] }): Point => [
  w.position[0] ?? 0,
  w.position[1] ?? 0,
];
function panels(town: Town) {
  return placed(town, "fence", "hurdle").map((w) => {
    const half = w.scale?.[0] ?? 1;
    return {
      a: move(middle(w), w.axis, -half),
      b: move(middle(w), w.axis, half),
    };
  });
}
const from = (p: Point, a: Point, b: Point) => distance(p, [a, b]);

// These rules hold for every lot. They check the finished town rather than
// the reasons for its layout.
function expectClear(town: Town) {
  const lots = town.parcels ?? [];
  const covered = (p: Point) => lots.some((l) => inside(l.ring, p));
  const objects = town.works.flatMap((w) =>
    "position" in w && w.part && !underfoot.has(w.part)
      ? [
          footprint(
            undefined,
            w.part === "hurdle" ? "fence" : w.part,
            middle(w),
            w.axis,
            w.scale,
          ),
        ]
      : [],
  );
  const wells = town.works.flatMap((w) =>
    w.kind === "well" && "position" in w ? [w] : [],
  );
  const fenced = placed(town, "fence", "hurdle", "end-post").map((w) =>
    footprint(
      undefined,
      w.part === "end-post" ? w.part : "fence",
      middle(w),
      w.axis,
      w.scale,
    ),
  );
  const others = town.works.flatMap((w) => {
    if (!("position" in w) || !w.part) return [];
    if (["fence", "hurdle", "end-post", "gate-foot"].includes(w.part))
      return [];
    if (w.part !== "well-apron")
      return [footprint(undefined, w.part, middle(w), w.axis, w.scale)];
    const bench = move(middle(w), left(w.axis), -1.67);
    return [
      corridor(move(bench, w.axis, -0.615), move(bench, w.axis, 0.615), 0.47),
    ];
  });
  const boxes = [...others, ...fenced].map((shape) => ({
    shape,
    box: bounds(shape),
  }));
  for (const [i, a] of boxes.slice(0, others.length).entries())
    for (const b of boxes.slice(i + 1))
      if (meet(a.box, b.box)) expect(overlap(a.shape, b.shape)).toBe(false);
  for (const lot of lots) {
    for (const { path, structure, well } of lot.routes ?? []) {
      const site = town.sites.find((s) => s.id === structure);
      expect(site?.courtDoor).toEqual(at(path, 0));
      for (const [i, b] of path.entries()) {
        expect(covered(b)).toBe(true);
        if (!i) continue;
        // Leave out the end, which follows the angle of the boundary.
        const a = at(path, i - 1),
          d = sub(b, a);
        const j = lot.ring.findIndex((p, k) => on(p, at(lot.ring, k + 1), b));
        const slope =
          j < 0
            ? 0
            : Math.abs(dot(d, edge(lot.ring, j)) / cross(d, edge(lot.ring, j)));
        // A fence on the boundary can belong to the lot behind.
        const stop = move(a, d, 1 - (0.57 * slope + 0.13) / length(d));
        if (dot(sub(stop, a), d) <= 1e-3) continue;
        const shape = corridor(a, stop, 1.13);
        expect(shape.every(covered)).toBe(true);
        expect(town.sites.some((s) => overlap(shape, s.ring))).toBe(false);
        expect(objects.some((o) => overlap(shape, o))).toBe(false);
        for (const w of wells) expect(inside(shape, middle(w))).toBe(false);
      }
      if (!well) continue;
      const target = wells.find((w) => w.id === well);
      if (!target) throw Error("Missing well");
      expect(length(sub(at(path, -1), middle(target)))).toBeLessThanOrEqual(
        2.45,
      );
    }
  }
}
function expectGatesInFences(town: Town) {
  const fences = panels(town);
  for (const gate of placed(town, "gate-foot")) {
    const p = middle(gate);
    expect(
      fences.some(
        ({ a, b }) =>
          Math.abs(cross(gate.axis, sub(a, p))) < 1e-3 &&
          Math.abs(cross(gate.axis, sub(b, p))) < 1e-3 &&
          Math.abs(from(p, a, b) - 0.76) < 0.25,
      ),
    ).toBe(true);
    expect(fences.every(({ a, b }) => from(p, a, b) > 0.7)).toBe(true);
  }
}
// The fence of a private yard is on its boundary or up to 1 m inside it. It
// can stop only for a building, a well or a path through it.
function expectEnclosed(town: Town) {
  const fences = panels(town);
  const paths = (town.parcels ?? []).flatMap((l) =>
    (l.routes ?? []).map((r) => r.path),
  );
  let count = 0;
  for (const lot of town.parcels ?? []) {
    const house = town.sites.find(
      (s) => s.kind === "house" && lot.structures.includes(s.id),
    );
    const faces = house?.courtFaces?.filter((f) => !f.doorOnly) ?? [];
    const [face] = faces;
    if (!house || !face) continue;
    // Open ground has fences only along its sides, clear of its lane.
    const open = lot.use === "well court";
    if (!open && lot.use !== "yard" && lot.use !== "shared yard") continue;
    count++;
    const out = left(unit(edge(house.ring, face.edge)));
    const depth = Math.max(
      ...faces.map((f) => dot(at(house.ring, f.edge), out)),
    );
    const back = Math.min(...lot.ring.map((p) => dot(p, out)));
    for (const [i, a] of lot.ring.entries()) {
      const side = edge(lot.ring, i);
      for (let t = 0.05; t < 1; t += 0.1) {
        const p = move(a, side, t);
        // Leave out the front of the lot.
        if (dot(p, out) > depth - 0.2) continue;
        if (open && dot(p, out) < back + 6.5) continue;
        if (open && Math.abs(dot(unit(side), out)) < 0.7) continue;
        const near =
          fences.some(({ a, b }) => from(p, a, b) < 1.15) ||
          // A building on the fence line takes the place of the fence.
          town.sites.some((s) => distance(p, s.ring) < 1.15) ||
          town.sites.some((s) => inside(s.ring, p)) ||
          town.works.some(
            (w) =>
              w.kind === "well" &&
              "position" in w &&
              length(sub(middle(w), p)) < 1.5,
          ) ||
          // A common fence also opens for the gates of the lot behind.
          paths.some((path) =>
            path.some((q, k) => k && from(p, at(path, k - 1), q) < 1.3),
          );
        expect(near).toBe(true);
      }
    }
  }
  return count;
}
function expectWells(town: Town, notes: string[]) {
  for (const lot of town.parcels ?? [])
    if (lot.use === "well court")
      expect(
        lot.routes?.some((r) => r.well) ||
          notes.some((n) => n.startsWith(`${lot.id}: No path to well`)),
      ).toBe(true);
}
function prepared(f: Fixture, parts?: Package["parts"]) {
  const notes: string[] = [];
  const town = project(f, parts, (owner, message) =>
    notes.push(`${owner}: ${message}`),
  );
  return { town, notes };
}

function turned(fixture: Fixture, angle: number) {
  const f = structuredClone(fixture);
  const c = Math.cos(angle),
    s = Math.sin(angle);
  const turn = ([x, y]: Point): Point => [c * x - s * y, s * x + c * y];
  const { layers } = f;
  for (const lot of layers.parcels) {
    lot.ring = lot.ring.map(turn);
    lot.fences = lot.fences?.map(([a, b]) => [turn(a), turn(b)]);
    for (const r of lot.routes ?? []) r.path = r.path.map(turn);
    for (const p of lot.points ?? []) p.at = turn(p.at);
  }
  for (const b of layers.structures) b.footprint = b.footprint.map(turn);
  for (const n of layers["street-nodes"]) n.at = turn(n.at);
  for (const r of layers["street-segments"]) r.via = r.via?.map(turn);
  for (const w of layers.water)
    if (w.kind === "well") w.at = turn(w.at);
    else w.line = [turn(w.line[0]), turn(w.line[1])];
  return f;
}
function expectSameLayout(fixture: Fixture, town: Town, angle: number) {
  const other = project(turned(fixture, angle));
  const c = Math.cos(angle),
    s = Math.sin(angle);
  const back = ([x, y]: Point): Point => [c * x + s * y, c * y - s * x];
  const list = (t: Town) =>
    t.works.flatMap((w) => ("position" in w && w.part ? [w] : []));
  const items = list(town),
    copies = list(other);
  expect(copies.map((w) => w.part)).toEqual(items.map((w) => w.part));
  for (const [i, w] of items.entries()) {
    const copy = at(copies, i);
    // The projection rounds a street door to the nearest 10 cm.
    expect(length(sub(back(middle(copy)), middle(w)))).toBeLessThan(0.1);
    expect(dot(back(copy.axis), w.axis)).toBeCloseTo(1);
  }
  expect(
    other.parcels?.map((l) => [l.use, l.routes?.map((r) => r.path.length)]),
  ).toEqual(
    town.parcels?.map((l) => [l.use, l.routes?.map((r) => r.path.length)]),
  );
}

// Adjoining lots with their rear boundaries on one line, at y = 0. The
// houses have the same front, so a deeper yard has a shallower house.
function terrace(
  lots: {
    width: number;
    depth: number;
    /** Height of the southwest corner above the rear line. */
    rear?: number;
    /** Width of the plot left free beside the house. */
    aside?: number;
    barn?: boolean;
    cottage?: boolean;
  }[],
  wells: Point[] = [],
) {
  const f = fixture();
  const front = Math.max(...lots.map((l) => l.depth)) + 10;
  const dm = ([x, y]: Point): Point => [
    Math.round(x * 10),
    Math.round((y - front - 3) * 10),
  ];
  at(f.layers["street-nodes"], 1).at = [1000, 0];
  f.layers.fortifications = [];
  f.layers.parcels = [];
  f.layers.structures = [];
  let x = 0;
  for (const [i, lot] of lots.entries()) {
    const { width, depth, rear = 0, aside = 0, barn, cottage } = lot;
    const box = (u: number, y0: number, v: number, y1: number): Point[] =>
      [
        [x + u, y0],
        [x + v, y0],
        [x + v, y1],
        [x + u, y1],
      ].map((p) => dm(p as Point));
    const id = `lot-${i}`;
    f.layers.parcels.push({
      id,
      ring: [dm([x, rear]), ...box(0, 0, width, front).slice(1)],
      frontage: [
        { along: "road", side: "right", from: x * 10, to: (x + width) * 10 },
      ],
    });
    f.seeds[`house-${i}`] = 37 + 5 * i;
    f.layers.structures.push({
      id: `house-${i}`,
      parcel: id,
      kind: "house",
      height: 920,
      footprint: box(0, depth, width - aside, front),
      entrances: [{ along: "road", side: "right", offset: x * 10 + 20 }],
    });
    if (barn) {
      f.seeds[`barn-${i}`] = 5;
      f.layers.structures.push({
        id: `barn-${i}`,
        parcel: id,
        kind: "barn",
        height: 500,
        footprint: box(0, depth - 5, 2, depth - 2),
      });
    }
    if (cottage) {
      f.seeds[`cottage-${i}`] = 9;
      f.layers.structures.push({
        id: `cottage-${i}`,
        parcel: id,
        kind: "cottage",
        height: 400,
        footprint: box(width - 3, depth - 6, width, depth - 3),
      });
    }
    x += width;
  }
  f.layers.water = wells.map((p, i) => ({
    id: `well-${i}`,
    kind: "well",
    at: dm(p),
  }));
  const local = ([x, y]: Point): Point => [x, y + front + 3];
  return { f, local };
}

// Add a second terrace behind the first, turned around to share its rear line.
function backToBack(first: Fixture, second: Fixture) {
  const f = structuredClone(first),
    g = structuredClone(second);
  const line = (t: Fixture) =>
    Math.min(...t.layers.parcels.flatMap((l) => l.ring.map((p) => p[1])));
  const middle = line(f) + line(g);
  const end = Math.max(
    ...f.layers.parcels.flatMap((l) => l.ring.map((p) => p[0])),
  );
  const turn = ([x, y]: Point): Point => [end - x, middle - y];
  const name = (id: string) => `back-${id}`;
  f.layers["street-nodes"].push(
    ...g.layers["street-nodes"].map((n) => ({
      id: name(n.id),
      at: turn(n.at),
    })),
  );
  f.layers["street-segments"].push(
    ...g.layers["street-segments"].map((r) => ({
      ...r,
      id: name(r.id),
      from: name(r.from),
      to: name(r.to),
    })),
  );
  f.layers.parcels.push(
    ...g.layers.parcels.map((l) => ({
      ...l,
      id: name(l.id),
      ring: l.ring.map(turn),
      frontage: l.frontage?.map((s) => ({ ...s, along: name(s.along) })),
    })),
  );
  f.layers.structures.push(
    ...g.layers.structures.map((b) => ({
      ...b,
      id: name(b.id),
      parcel: name(b.parcel),
      footprint: b.footprint.map(turn),
      entrances: b.entrances?.map((e) => ({ ...e, along: name(e.along) })),
    })),
  );
  for (const [id, seed] of Object.entries(g.seeds)) f.seeds[name(id)] = seed;
  return f;
}

test("a shared lane passes a well inside the yard and leads to it", () => {
  const { f, local } = yard(8, 8, { wells: [[1.5, 2]] });
  const town = project(f);
  const route = at(town.parcels?.[0]?.routes ?? [], 0);
  expect(route.well).toBe("well-0");
  const end = local(at(route.path, -1));
  expect(end[0]).toBeCloseTo(1.5);
  expect(end[1]).toBeCloseTo(3.83);
  expect(town.parcels?.[0]?.use).toBe("well court");
  expectClear(town);
});

test("an inferred path stops short of a building part of the way along the yard", () => {
  const { f, local } = yard(8, 18, {
    buildings: [
      [
        [2, 1],
        [6, 1],
        [6, 5],
        [2, 5],
      ],
    ],
  });
  at(f.layers.structures, 1).kind = "barn";
  const town = project(f);
  const [route] = town.parcels?.[0]?.routes ?? [];
  if (!route) throw Error("Missing route");
  expect(local(at(route.path, -1))[1]).toBeCloseTo(5.6);
  expect(route.gate).toBeUndefined();
  expectClear(town);
});

test("inferred paths in a shared court fit its slanted rear boundary", () => {
  const f = structuredClone(weavers);
  const lot = at(f.layers.parcels, 0);
  delete lot.routes;
  const fenced = project(f);
  expect(fenced.parcels?.[0]?.routes).toHaveLength(2);
  expectClear(fenced);
  delete lot.fences;
  const open = project(f);
  const dyer = open.parcels?.[0]?.routes?.find((r) => r.structure === "dyer");
  // The boundary falls from (-6, 22) to (-21, 24).
  expect(at(dyer?.path ?? [], -1)[1]).toBeCloseTo(22 + (4 * 2) / 15);
  expectClear(open);
});

test("a steep rear boundary has a path but no gate", () => {
  const { f } = yard(8, 10, {
    rear: [
      [0, 0],
      [8, 6],
    ],
  });
  const town = project(f);
  const [route] = town.parcels?.[0]?.routes ?? [];
  expect(route?.path).toHaveLength(2);
  expect(route?.gate).toBeUndefined();
  expect(placed(town, "gate-foot")).toEqual([]);
  expectClear(town);
});

test("a door beside a well needs no path", () => {
  for (const gap of [1.3, 1.5, 2, 2.4]) {
    const { f } = yard(8, 6, { wells: [[4, 6 - gap]] });
    const town = project(f);
    const [route] = town.parcels?.[0]?.routes ?? [];
    expect(route?.well).toBe("well-0");
    expect(route?.path).toHaveLength(1);
    expect(town.sites[0]?.courtDoor).toEqual(at(route?.path ?? [], 0));
  }
});

test("a survey point along a straight boundary is not a corner", () => {
  const { f, local } = yard(8, 8, {
    rear: [
      [0, 0],
      [4, 0],
      [8, 0],
    ],
  });
  const town = project(f);
  const gate = town.parcels?.[0]?.routes?.[0]?.gate;
  if (!gate) throw Error("Missing gate");
  expect(local(gate)[0]).toBeCloseTo(4);
  expect(local(gate)[1]).toBeCloseTo(1);
  expect(placed(town, "gate-foot")).toHaveLength(1);
});

test("an inferred gate moves away from a corner of the boundary", () => {
  const { f, local } = yard(8, 8, {
    rear: [
      [0, 0],
      [4, 1],
      [8, 0],
    ],
  });
  const town = project(f);
  const gate = town.parcels?.[0]?.routes?.[0]?.gate;
  if (!gate) throw Error("Missing gate");
  expect(local(gate)[0]).toBeCloseTo(4.8);
  expectClear(town);
});

test("a deep yard has room for a fruit tree beside the path", () => {
  const parts = { ...catalogue().parts, "fruit-tree": clearance(1.83) };
  for (const width of [5.8, 6.3, 8])
    expect(
      placed(project(yard(width, 16).f, parts), "fruit-tree"),
    ).toHaveLength(1);
});

test("a surveyed fence replaces the inferred fences and holds the gate", () => {
  const { f, local } = yard(8, 8, {
    fences: [
      [
        [0, 8],
        [0, 0],
      ],
      [
        [0, 0],
        [8, 0],
      ],
      [
        [8, 0],
        [8, 8],
      ],
    ],
  });
  const town = project(f);
  const gates = placed(town, "gate-foot");
  expect(gates).toHaveLength(1);
  const panels = placed(town, "fence", "hurdle").map((w) => ({
    at: local([w.position[0], w.position[1]]),
    half: w.scale?.[0] ?? 1,
    axis: w.axis,
  }));
  const total = (list: typeof panels) =>
    list.reduce((sum, p) => sum + 2 * p.half, 0);
  const rear = panels.filter((p) => p.axis[0] === 1);
  expect(rear.every((p) => Math.abs(p.at[1]) < 1e-6)).toBe(true);
  expect(total(rear)).toBeCloseTo(8 - 1.52);
  expect(total(panels) - total(rear)).toBeCloseTo(16);
  expect(
    Math.min(...rear.map((p) => Math.abs(p.at[0] - 4) - p.half)),
  ).toBeCloseTo(0.76);
  expectClear(town);
});

test("neighbours on a sloping street share one side fence", () => {
  const f = fixture();
  const turn = ([x, y]: Point): Point => [
    Math.round(0.8 * x - 0.6 * y),
    Math.round(0.6 * x + 0.8 * y),
  ];
  for (const s of f.layers.structures) s.footprint = s.footprint.map(turn);
  for (const lot of f.layers.parcels) lot.ring = lot.ring.map(turn);
  for (const n of f.layers["street-nodes"]) n.at = turn(n.at);
  f.layers.fortifications = [];
  const town = project(f);
  // Turn the panels back to find those on the common boundary.
  const common = placed(town, "fence").filter(({ position: [x, y], axis }) => {
    const across = 0.8 * x + 0.6 * y;
    return (
      Math.abs(across - 6) < 1e-3 &&
      Math.abs(0.8 * axis[0] + 0.6 * axis[1]) < 1e-3
    );
  });
  expect(
    common.reduce((sum, w) => sum + 2 * (w.scale?.[0] ?? 1), 0),
  ).toBeCloseTo(5);
});

/**
 * A row of houses with yards on both sides of a street, in decimetres. The
 * street starts at an angle and can curve to the left. Fronts stand `off`
 * from its edges, and every corner is rounded.
 */
function row(angle: number, radius = Infinity, off = 0) {
  const f = fixture();
  const width = 60,
    count = 4;
  const place = (along: number, across: number): Point => {
    const bend = along / radius;
    const [x, y]: Point = bend
      ? [
          (radius - across) * Math.sin(bend),
          radius - (radius - across) * Math.cos(bend),
        ]
      : [along, across];
    return [
      Math.round(x * Math.cos(angle) - y * Math.sin(angle)),
      Math.round(x * Math.sin(angle) + y * Math.cos(angle)),
    ];
  };
  const line = Array.from({ length: 13 }, (_, i) => place(i * 35, 0));
  const measured = [0];
  for (const [i, p] of line.slice(1).entries())
    measured.push(at(measured, i) + Math.round(length(sub(p, at(line, i)))));
  const offset = (along: number) => {
    const i = Math.floor(along / 35);
    const [a, b] = [at(measured, i), at(measured, i + 1)];
    return Math.round(a + (b - a) * (along / 35 - i));
  };
  const { layers } = f;
  layers.fortifications = [];
  layers["street-nodes"] = [
    { id: "west", at: at(line, 0) },
    { id: "east", at: at(line, -1) },
  ];
  layers["street-segments"] = [
    { id: "road", from: "west", to: "east", width, via: line.slice(1, -1) },
  ];
  layers.parcels = [];
  layers.structures = [];
  f.seeds = {};
  for (const side of ["left", "right"] as const)
    for (let i = 0; i < count; i++) {
      const from = 20 + i * 80,
        to = from + 80;
      const box = (depth: number) => {
        const near = width / 2 + off;
        const ring = [
          [from, near],
          [to, near],
          [to, near + depth],
          [from, near + depth],
        ] as Point[];
        return side === "left"
          ? ring.map(([u, v]) => place(u, v))
          : ring.map(([u, v]) => place(u, -v)).reverse();
      };
      const id = `${side}-${i}`;
      f.seeds[id] = 37 + 5 * i;
      layers.parcels.push({
        id: `${id}-lot`,
        ring: box(260),
        frontage: [{ along: "road", side, from: offset(from), to: offset(to) }],
      });
      layers.structures.push({
        id,
        parcel: `${id}-lot`,
        kind: "house",
        height: 920,
        footprint: box(90 + 10 * (i % 3)),
        entrances: [{ along: "road", side, offset: offset(from + 40) }],
      });
    }
  return f;
}
const angles = [0, 3, 17, 45, 76, 133, 200, 291].map(
  (a) => (a * Math.PI) / 180,
);

function expectHomes(f: Fixture, off = 0) {
  const { town, notes } = prepared(f);
  expect(notes).toEqual([]);
  expectClear(town);
  for (const [i, site] of town.sites.entries()) {
    const size = (e: number) => length(edge(site.ring, e));
    // The whole front faces the street, and the door is in the middle of it.
    const fronts = (site.streets ?? []).toSorted((a, b) => a.start - b.start);
    const front = at(fronts, 0).edge;
    expect(new Set(fronts.map((s) => s.edge)).size).toBe(1);
    let covered = 0;
    for (const s of fronts) {
      expect(s.start).toBeLessThanOrEqual(covered + 1e-6);
      covered = Math.max(covered, s.end);
      expect(s.margins[0]).toBeLessThan(Math.max(0, off / 10) + 0.3);
    }
    expect(covered).toBeCloseTo(size(front));
    const match = site.entrances?.[0]?.match;
    if (!match) throw Error(`No door at ${site.id}`);
    expect(at(site.streets ?? [], match.street).edge).toBe(front);
    expect(Math.abs(match.distance - size(front) / 2)).toBeLessThan(0.3);
    // The party walls are blank, and the rear wall has a door to a yard.
    const inner = i % 4 === 1 || i % 4 === 2;
    expect(new Set(site.shared?.map((s) => s.edge)).size).toBe(inner ? 2 : 1);
    expect(site.courtFaces).toHaveLength(1);
    expect(site.courtFaces?.[0]?.edge).toBe((front + 2) % 4);
    const lot = town.parcels?.find((p) => p.structures.includes(site.id));
    expect(lot?.use).toBe("yard");
    expect(lot?.routes?.[0]?.gate).toBeDefined();
  }
  return town;
}
test("houses on a slanted street have street doors and yards at any angle", () => {
  for (const angle of angles) {
    const town = expectHomes(row(angle));
    // A deep yard has a tree as well as beds, though its corners are rounded.
    expect(placed(town, "sapling").length).toBeGreaterThan(0);
  }
});
test("houses on both sides of a curve have street doors and yards", () => {
  for (const angle of angles)
    for (const radius of [900, 1500]) expectHomes(row(angle, radius));
});
test("a front can stand to either side of the edge of its street", () => {
  for (const angle of [at(angles, 2), at(angles, 5)])
    for (const off of [-25, -5, 5, 10]) {
      expectHomes(row(angle, Infinity, off), off);
      expectHomes(row(angle, 1500, off), off);
    }
  // Validation refuses a lot this far from the street.
  for (const site of project(row(0, Infinity, 12)).sites)
    expect(site.streets).toEqual([]);
});
test("a rear wall on the boundary of its lot has no yard", () => {
  for (const angle of angles) {
    const f = row(angle);
    for (const s of f.layers.structures)
      s.footprint = f.layers.parcels.find((p) => p.id === s.parcel)?.ring ?? [];
    for (const site of project(f).sites)
      expect(site.courtFaces).toBeUndefined();
  }
});

/**
 * A town of lots along the axes, with a corner lot on each side of a crossing,
 * a sharp corner, the head of a street, and lots that are narrow, shallow, set
 * back, or wider than their houses.
 */
function straightTown() {
  const f = fixture();
  const { layers } = f;
  layers.fortifications = [];
  layers["street-nodes"] = Object.entries({
    west: [0, 0],
    crossing: [400, 0],
    sharp: [1200, 0],
    east: [1400, 0],
    north: [400, 600],
    head: [900, 310],
    close: [900, 500],
    slant: [900, -400],
  }).map(([id, p]) => ({ id, at: p as Point }));
  layers["street-segments"] = [
    { id: "road-1", from: "west", to: "crossing", width: 60 },
    { id: "road-2", from: "crossing", to: "sharp", width: 60 },
    { id: "road-3", from: "sharp", to: "east", width: 60 },
    { id: "cross", from: "crossing", to: "north", width: 40 },
    { id: "close", from: "close", to: "head", width: 60 },
    { id: "slant", from: "sharp", to: "slant", width: 40 },
  ];
  layers.parcels = [];
  layers.structures = [];
  f.seeds = {};
  type Claims = NonNullable<Fixture["layers"]["parcels"][number]["frontage"]>;
  const add = (
    id: string,
    ring: Point[],
    footprint: Point[],
    frontage: Claims,
    door = 0.5,
    claim = at(frontage, 0),
  ) => {
    f.seeds[id] = 37 + 5 * layers.structures.length;
    layers.parcels.push({ id: `${id}-lot`, ring, frontage });
    layers.structures.push({
      id,
      parcel: `${id}-lot`,
      kind: "house",
      height: 920,
      footprint,
      entrances: [
        {
          along: claim.along,
          side: claim.side,
          offset: Math.round(claim.from + door * (claim.to - claim.from)),
        },
      ],
    });
  };
  const lot = (
    id: string,
    [x, u]: Point,
    { deep = 260, house = 100, wide = u - x, back = 0, yard = 0 } = {},
    others: Claims = [],
  ) => {
    const [road, base] = x < 400 ? ["road-1", 0] : ["road-2", 400];
    const front = 30 + yard;
    add(
      id,
      box(x, front, u, front + deep),
      box(x, front + back, x + wide, front + back + house),
      [
        { along: road, side: "left", from: x - base, to: u - base },
        ...others,
      ] as Claims,
    );
  };
  lot("plain", [0, 80]);
  lot("narrow", [80, 130]);
  lot("passage", [130, 210], { wide: 60, house: 110 });
  lot("shallow", [210, 290], { deep: 150 });
  lot("corner", [290, 380], {}, [
    { along: "cross", side: "left", from: 30, to: 290 },
  ]);
  lot("far-corner", [420, 500], { house: 90 }, [
    { along: "cross", side: "right", from: 30, to: 290 },
  ]);
  lot("apart", [500, 570], { wide: 69 });
  lot("strip", [570, 650], { deep: 101 });
  lot("short", [650, 740], { yard: 10 });
  lot("forecourt", [740, 820], { back: 30 });
  add("head", box(860, 100, 940, 320), box(860, 220, 940, 320), [
    { along: "close", side: "centre", from: 165, to: 190 },
  ]);
  // The street that the door is not on comes first.
  const claims: Claims = [
    { along: "slant", side: "right", from: 20, to: 250 },
    { along: "road-2", side: "right", from: 600, to: 752 },
  ];
  add(
    "sharp",
    [
      [1000, -188],
      [1034, -188],
      [1152, -30],
      [1000, -30],
    ],
    [
      [1000, -130],
      [1077, -130],
      [1152, -30],
      [1000, -30],
    ],
    claims,
    0.9,
    at(claims, 1),
  );
  return f;
}

/** Turn a town, and round every corner to a decimetre. */
function turnedAndRounded(fixture: Fixture, angle: number) {
  const f = turned(fixture, angle);
  const round = (p: Point): Point => [Math.round(p[0]), Math.round(p[1])];
  for (const lot of f.layers.parcels) lot.ring = lot.ring.map(round);
  for (const s of f.layers.structures) s.footprint = s.footprint.map(round);
  for (const n of f.layers["street-nodes"]) n.at = round(n.at);
  for (const r of f.layers["street-segments"]) r.via = r.via?.map(round);
  return f;
}

test("a slanted lot gets what the same lot gets on a straight street", () => {
  const straight = straightTown();
  const { town, notes } = prepared(straight);
  const site = (id: string) => {
    const found = town.sites.find((s) => s.id === id);
    if (!found) throw Error(`Missing ${id}`);
    return found;
  };
  const claims = (id: string) =>
    site(id).streets?.map((s) => `${s.segment} ${s.edge}`);
  expect(claims("corner")).toEqual(["road-1 0", "cross 1"]);
  // The slanted street also faces the rear wall, but only across the yard.
  expect(claims("sharp")).toEqual(["slant 1", "road-2 2"]);
  expect(site("sharp").courtFaces?.map((s) => s.edge)).toEqual([0]);
  expect(claims("short")).toEqual(["road-2 0"]);
  expect(claims("head")).toEqual([]);
  expect(site("apart").shared?.map((s) => s.edge)).toEqual([3]);
  // A street, a stretch of it or a wall is the same to within the rounding.
  // At a few other angles, two corners 10 cm apart round to the same point.
  const near = (a: number, b: number, by = 0.3) =>
    expect(Math.abs(a - b)).toBeLessThan(by);
  const spans = <T extends { edge: number; start: number; end: number }>(
    list: T[] = [],
  ) => list.toSorted((a, b) => a.edge - b.edge || a.start - b.start);
  for (const angle of angles.slice(1)) {
    const other = prepared(turnedAndRounded(straight, angle));
    expect(other.notes).toEqual(notes);
    expectClear(other.town);
    for (const [i, a] of town.sites.entries()) {
      const b = at(other.town.sites, i);
      const same = (x: Interval[] = [], y: Interval[] = []) => {
        const copies = spans(y);
        expect([a.id, ...copies.map((s) => s.edge)]).toEqual([
          a.id,
          ...spans(x).map((s) => s.edge),
        ]);
        for (const [k, s] of spans(x).entries()) {
          near(at(copies, k).start, s.start);
          near(at(copies, k).end, s.end);
        }
      };
      same(a.streets, b.streets);
      same(a.shared, b.shared);
      same(a.courtFaces, b.courtFaces);
      for (const [k, s] of spans(a.streets).entries()) {
        const copy = at(spans(b.streets), k);
        expect(copy.segment).toBe(s.segment);
        near(copy.margins[0], s.margins[0]);
      }
      const [door, copy] = [a, b].map((s) => s.entrances?.[0]?.match);
      expect(!!copy).toBe(!!door);
      if (door && copy) {
        near(copy.distance, door.distance);
        expect(at(b.streets ?? [], copy.street).edge).toBe(
          at(a.streets ?? [], door.street).edge,
        );
      }
    }
    // The yards have the same uses, paths and furniture in the same places.
    const yards = (t: Town) =>
      t.parcels?.map((p) => [
        p.id,
        p.use,
        p.routes?.map((r) => [r.path.length, !!r.gate]),
      ]);
    expect(yards(other.town)).toEqual(yards(town));
    const [c, s] = [Math.cos(angle), Math.sin(angle)];
    const furniture = (t: Town) =>
      t.works.flatMap((w) =>
        "position" in w &&
        w.part &&
        !["fence", "hurdle", "end-post"].includes(w.part)
          ? [w]
          : [],
      );
    const items = furniture(town),
      copies = furniture(other.town);
    expect(copies.map((w) => w.part)).toEqual(items.map((w) => w.part));
    for (const [k, w] of items.entries()) {
      const [x, y] = middle(at(copies, k));
      near(length(sub([c * x + s * y, c * y - s * x], middle(w))), 0, 0.4);
    }
    const fenced = (t: Town) =>
      placed(t, "fence", "hurdle").reduce(
        (n, w) => n + 2 * (w.scale?.[0] ?? 1),
        0,
      );
    near(fenced(other.town) / fenced(town), 1, 0.03);
  }
});

const box = (x: number, y: number, u: number, v: number): Point[] => [
  [x, y],
  [u, y],
  [u, v],
  [x, v],
];
/** One house on the straight street of a row, with its lot and footprint replaced. */
function lone(ring: Point[], footprint: Point[], angle = 0) {
  const f = row(0);
  const { layers } = f;
  layers.parcels = layers.parcels.slice(0, 1);
  layers.structures = layers.structures.slice(0, 1);
  at(layers.parcels, 0).ring = ring;
  at(layers.structures, 0).footprint = footprint;
  return angle ? turnedAndRounded(f, angle) : f;
}
test("a side of the lot that leans in behind a house limits what projects there", () => {
  const f = lone(
    [
      [20, 30],
      [100, 30],
      [100, 290],
      [80, 290],
      [20, 130],
    ],
    [
      [20, 30],
      [100, 30],
      [100, 130],
      [20, 130],
    ],
  );
  const site = at(project(f).sites, 0);
  expect(site.courtFaces?.map((s) => s.edge)).toEqual([2]);
  // The depth is constant as far as the corner of the lot.
  const depths = site.projections
    ?.filter((p) => p.edge === 2)
    .map((p) => [p.start, p.end, ...p.distance].map((n) => Math.round(n)));
  expect(depths).toEqual([
    [0, 2, 16, 16],
    [2, 8, 16, 0],
  ]);
});
test("a house between two streets faces both, on a slant as on a straight street", () => {
  for (const angle of angles) {
    const f = lone(box(20, 30, 100, 290), box(20, 30, 100, 130));
    const { layers } = f;
    layers["street-nodes"].push(
      { id: "rear-west", at: [-200, 310] },
      { id: "rear-east", at: [420, 310] },
    );
    layers["street-segments"].push({
      id: "rear",
      from: "rear-west",
      to: "rear-east",
      width: 40,
    });
    const rear = { along: "rear", side: "right" as const, from: 220, to: 300 };
    layers.parcels[0]?.frontage?.push(rear);
    const site = at(project(turnedAndRounded(f, angle)).sites, 0);
    const edges = site.streets?.map((s) => s.edge);
    expect([...new Set(edges)]).toEqual([0, 2]);
    expect(site.courtFaces).toBeUndefined();
  }
});
test("the yard of a house with a splayed corner doesn't depend on where its footprint begins", () => {
  const ring: Point[] = [
    [20, 30],
    [100, 30],
    [100, 290],
    [20, 290],
  ];
  const house: Point[] = [
    [20, 30],
    [100, 30],
    [100, 125],
    [80, 135],
    [20, 135],
  ];
  for (const angle of angles.slice(1))
    for (let i = 0; i < house.length; i++) {
      const turnedHouse = [...house.slice(i), ...house.slice(0, i)];
      const town = project(lone(ring, turnedHouse, angle));
      const site = at(town.sites, 0);
      expect(site.courtFaces?.map((s) => (s.edge + i) % 5)).toEqual([3]);
      const [door, end] = town.parcels?.[0]?.routes?.[0]?.path ?? [];
      if (!door || !end) throw Error("Missing path");
      const along = unit(sub(end, door));
      expect(dot(along, [-Math.sin(angle), Math.cos(angle)])).toBeCloseTo(1, 2);
    }
});
test("a street doesn't run over a part of a front that the lot doesn't claim", () => {
  for (const angle of angles) {
    const f = lone(box(20, 30, 100, 290), box(20, 30, 100, 130));
    const claim = f.layers.parcels[0]?.frontage?.[0];
    if (claim) claim.from += 10;
    const site = at(project(turnedAndRounded(f, angle)).sites, 0);
    expect(site.streets?.length).toBeGreaterThan(0);
    for (const s of site.streets ?? []) expect(s.start).toBeGreaterThan(0.8);
  }
});

/** A house with its lot in a row along a straight street, in decimetres. */
type Plan = {
  ring?: Point[];
  footprint: Point[];
  /** Another house on the same lot. */
  rear?: Point[];
  /** Streets besides the one in front, and the lot's claims to them. */
  streets?: { id: string; line: Point[]; width: number }[];
  claims?: Fixture["layers"]["parcels"][number]["frontage"];
  entrances?: Fixture["layers"]["structures"][number]["entrances"];
};
/** A street behind a row, at an angle to its rear walls. */
const oblique = {
  id: "oblique",
  line: [
    [0, 125],
    [200, 425],
  ] as Point[],
  width: 40,
};
const cases: Record<string, Plan[]> = {
  "a house as deep as its lot, with a passage beside it": [
    { footprint: box(20, 30, 80, 290) },
  ],
  "a wing that reaches the rear boundary": [
    {
      footprint: [
        [20, 30],
        [100, 30],
        [100, 130],
        [60, 130],
        [60, 290],
        [20, 290],
      ],
    },
  ],
  "a rear house that sees the street through a passage": [
    { footprint: box(20, 30, 80, 130), rear: box(20, 170, 100, 260) },
  ],
  "a splayed corner between two streets": [
    {
      ring: box(20, 30, 180, 190),
      footprint: [
        [20, 30],
        [100, 30],
        [180, 97],
        [180, 130],
        [20, 130],
      ],
      streets: [
        {
          id: "side",
          line: [
            [200, 0],
            [200, 500],
          ],
          width: 40,
        },
      ],
      claims: [{ along: "side", side: "left", from: 30, to: 190 }],
      entrances: [{ along: "side", side: "left", offset: 60 }],
    },
  ],
  "neighbours that both stand back from the street": [
    { footprint: box(20, 50, 100, 150) },
    { footprint: box(20, 60, 100, 160) },
  ],
  "an oblique rear wall": [
    {
      footprint: [
        [20, 30],
        [100, 30],
        [100, 110],
        [20, 131],
      ],
    },
  ],
  "a lot whose sides lean in": [
    {
      ring: [
        [20, 30],
        [100, 30],
        [73, 290],
        [47, 290],
      ],
      footprint: [
        [20, 30],
        [100, 30],
        [90, 130],
        [30, 130],
      ],
    },
  ],
  "a house 10 cm in front of its rear boundary": [
    { footprint: box(20, 30, 100, 289) },
  ],
  "a corner house without an entrance": [
    {
      ring: box(20, 30, 180, 290),
      // The footprint begins at the wall on the side street.
      footprint: [
        [180, 30],
        [180, 130],
        [20, 130],
        [20, 30],
      ],
      streets: [
        {
          id: "side",
          line: [
            [200, 0],
            [200, 500],
          ],
          width: 40,
        },
      ],
      claims: [{ along: "side", side: "left", from: 30, to: 290 }],
      entrances: [],
    },
  ],
  "a house inside a bend of its street": [
    {
      ring: box(20, 30, 180, 290),
      footprint: box(20, 60, 150, 160),
      streets: [
        {
          id: "bent",
          line: [
            [-300, 0],
            [210, 0],
            [210, 500],
          ],
          width: 60,
        },
      ],
      claims: [{ along: "bent", side: "left", from: 320, to: 800 }],
      entrances: [{ along: "bent", side: "left", offset: 505 }],
    },
  ],
  "a rear wall that is partly on the boundary": [
    {
      ring: [
        [20, 30],
        [140, 30],
        [140, 230],
        [90, 230],
        [90, 130],
        [20, 130],
      ],
      footprint: box(20, 30, 140, 130),
    },
  ],
  "a rear wall that is partly shared, on an oblique street": [
    {
      ring: box(20, 30, 180, 330),
      footprint: box(20, 30, 100, 130),
      rear: box(20, 130, 40, 170),
      streets: [oblique],
      claims: [{ along: "oblique", side: "right", from: 0, to: 380 }],
    },
  ],
  "a wedge behind the house, on an oblique street": [
    {
      ring: [
        [20, 30],
        [100, 30],
        [100, 250],
        [20, 130],
      ],
      footprint: box(20, 30, 100, 130),
      streets: [oblique],
      claims: [{ along: "oblique", side: "right", from: 0, to: 380 }],
    },
  ],
  "an entrance on a street that isn't recorded": [
    {
      footprint: box(20, 30, 100, 130),
      entrances: [
        { along: "road", side: "left", offset: 460 },
        { along: "gone", side: "left", offset: 460 },
      ],
    },
  ],
};
function planned(plans: Plan[]) {
  const f = row(0);
  const { layers } = f;
  const [lot] = layers.parcels,
    [house] = layers.structures;
  if (!lot || !house) throw Error("Missing house");
  // Far enough apart that rounding hardly turns the street.
  layers["street-nodes"] = [
    { id: "west", at: [-400, 0] },
    { id: "east", at: [820, 0] },
  ];
  layers["street-segments"] = [
    { id: "road", from: "west", to: "east", width: 60 },
  ];
  layers.parcels = [];
  layers.structures = [];
  for (const [i, plan] of plans.entries()) {
    const right = (ring: Point[]) =>
      ring.map(([x, y]): Point => [x + 80 * i, y]);
    const ring = plan.ring ?? box(20, 30, 100, 290);
    const [from, to] = [0, 1].map((k) => at(ring, k)[0] + 80 * i + 400);
    if (from === undefined || to === undefined) continue;
    const own = { along: "road", side: "left" as const, from, to };
    const parcel = `lot-${i}`;
    layers.parcels.push({
      id: parcel,
      ring: right(ring),
      frontage: [own, ...(plan.claims ?? [])],
    });
    for (const [k, footprint] of [plan.footprint, plan.rear].entries()) {
      if (!footprint) continue;
      const id = `house-${i}-${k}`;
      f.seeds[id] = 37 + 5 * i;
      const middle = { along: "road", side: "left" as const };
      // The passage beside the front house leads to the one behind it.
      const offset = k ? to - 10 : (from + to) / 2;
      layers.structures.push({
        ...house,
        id,
        parcel,
        footprint: right(footprint),
        entrances: plan.entrances ?? [{ ...middle, offset }],
      });
    }
    for (const { id, line, width } of plan.streets ?? []) {
      layers["street-nodes"].push(
        { id: `${id}-0`, at: at(line, 0) },
        { id: `${id}-1`, at: at(line, -1) },
      );
      layers["street-segments"].push({
        id,
        from: `${id}-0`,
        to: `${id}-1`,
        width,
        via: line.slice(1, -1),
      });
    }
  }
  return f;
}
/** What a town's lots get. */
function gets(town: Town) {
  const spans = (list: Interval[] = []) =>
    list.map((s) => [`edge ${s.edge}`, s.start, s.end]);
  return {
    sites: town.sites.map((s) => ({
      id: s.id,
      streets: s.streets?.map((x) => [x.segment, ...spans([x]).flat()]),
      shared: spans(s.shared),
      yards: spans(s.courtFaces),
      doors: s.entrances?.map(
        ({ match }) => match && at(s.streets ?? [], match.street).edge,
      ),
      room: s.projections?.map((p) => [p.edge, p.distance.some((d) => d > 1)]),
    })),
    lots: town.parcels?.map((p) => [p.use, p.routes?.length]),
    works: town.works.flatMap((w) =>
      "part" in w && !["end-post", "fence", "hurdle"].includes(w.part ?? "")
        ? [w.part]
        : [],
    ),
  };
}
/** Expect the same lots, with lengths equal to within the rounding. */
function expectAlike(copy: unknown, original: unknown) {
  const lengths: number[][] = [copy, original].map(() => []);
  const [a, b] = [copy, original].map((x, i) =>
    JSON.stringify(x, (_, v) => {
      if (typeof v !== "number") return v;
      lengths[i]?.push(v);
      return "length";
    }),
  );
  expect(a).toBe(b ?? "");
  for (const [i, n] of (lengths[0] ?? []).entries())
    expect(Math.abs(n - (lengths[1]?.[i] ?? NaN))).toBeLessThan(0.4);
}
for (const [name, plans] of Object.entries(cases))
  test(`${name} is the same on a slanted street`, () => {
    const straight = planned(plans);
    const expected = gets(project(straight));
    for (const angle of angles.slice(1)) {
      const town = project(turnedAndRounded(straight, angle));
      expectAlike(gets(town), expected);
    }
  });
test("lots a little out of square with a long street have full yards", () => {
  // The sides run in steps of (11, -2), which is 0.4° from square.
  const rings: Point[][] = [
    [703, -878, 719, -790, 455, -742, 439, -830],
    [719, -790, 734, -711, 459, -661, 444, -740],
    [734, -711, 746, -648, 460, -596, 448, -659],
    [746, -648, 760, -574, 496, -526, 482, -600],
    [760, -574, 779, -476, 504, -426, 485, -524],
  ].map((n) => [0, 2, 4, 6].map((i): Point => [n[i] ?? 0, n[i + 1] ?? 0]));
  const f = planned([{ footprint: box(20, 30, 100, 130) }]);
  const [house] = f.layers.structures;
  if (!house) throw Error("Missing house");
  f.layers["street-nodes"] = [
    { id: "west", at: [700, -1000] },
    { id: "east", at: [900, 60] },
  ];
  f.layers.parcels = rings.map((ring, i) => ({ id: `lot-${i}`, ring }));
  f.layers.structures = rings.map(([a, b, c, d], i) => {
    if (!a || !b || !c || !d) throw Error("Missing corner");
    const back = (p: Point): Point => [p[0] - 99, p[1] + 18];
    f.seeds[`house-${i}`] = 37;
    const claim = [a, b].map((p) =>
      Math.round(dot(sub(p, [700, -1000]), unit([200, 1060]))),
    );
    const [from = 0, to = 0] = claim;
    const lot = f.layers.parcels[i];
    if (lot) lot.frontage = [{ along: "road", side: "left", from, to }];
    return {
      ...house,
      id: `house-${i}`,
      parcel: `lot-${i}`,
      footprint: [a, b, back(b), back(a)],
      entrances: [
        { along: "road", side: "left", offset: Math.round((from + to) / 2) },
      ],
    };
  });
  const town = project(f);
  expect(placed(town, "sapling")).toHaveLength(rings.length);
  for (const s of town.sites) expect(s.entrances?.[0]?.match).toBeDefined();
});
test("a yard on a street just off the axes is laid out like one along them", () => {
  const straight = planned([{ footprint: box(20, 30, 100, 130) }]);
  const { works } = gets(project(straight));
  expect(works).toContain("sapling");
  for (const degrees of [0.3, 0.6, 1, 2, 89.5]) {
    const f = turnedAndRounded(straight, (degrees * Math.PI) / 180);
    expect(gets(project(f)).works).toEqual(works);
  }
});

test("only the part of a rear wall with land behind it faces a yard", () => {
  const plans = (name: string) => at(Object.values({ [name]: cases[name] }), 0);
  const site = (name: string) =>
    at(project(planned(plans(name) ?? [])).sites, 0);
  const partly = site("a rear wall that is partly on the boundary");
  expect(partly.courtFaces).toEqual([{ edge: 2, start: 0, end: 5 }]);
  const wedge = site("a wedge behind the house, on an oblique street");
  expect(wedge.courtFaces?.map((s) => s.edge)).toEqual([2]);
  // A wall that a neighbour covers in part keeps its street.
  const shared = site(
    "a rear wall that is partly shared, on an oblique street",
  );
  expect(shared.shared?.map((s) => s.edge)).toEqual([2]);
  expect(shared.streets?.map((s) => s.edge)).toContain(2);
});
test("houses outside a curve of 20 m radius face the street to their corners", () => {
  for (const angle of angles) {
    const f = row(angle, 200);
    const { layers } = f;
    layers.parcels = layers.parcels.filter((p) => p.id.startsWith("right"));
    layers.structures = layers.structures.filter((s) =>
      s.id.startsWith("right"),
    );
    expectHomes(f);
  }
});

/** Lots with a house each, as recorded. */
function recorded(lots: { ring: Point[]; footprint?: Point[] }[]) {
  const { layers } = fixture();
  const [lot] = layers.parcels,
    [house] = layers.structures;
  if (!lot || !house) throw Error("Missing house");
  layers.parcels = lots.map(({ ring }, i) => ({ ...lot, id: `${i}`, ring }));
  layers.structures = lots.flatMap(({ footprint }, i) =>
    footprint ? [{ ...house, id: `${i}`, parcel: `${i}`, footprint }] : [],
  );
  return layers;
}
const placedHouses = (layers: Fixture["layers"]) =>
  align(layers).layers.structures.map((s) => s.footprint);
/** How far a point is from the line through a wall. */
const offLine = (ring: Point[], wall: number, p: Point) =>
  Math.abs(cross(unit(edge(ring, wall)), sub(p, at(ring, wall))));

test("exact lots keep the houses that are recorded", () => {
  for (const lot of [
    // A gap of 10 cm beside the house and behind it.
    { ring: box(0, 0, 80, 260), footprint: box(0, 0, 79, 100) },
    { ring: box(0, 0, 80, 101), footprint: box(0, 0, 80, 100) },
    // A rear wall that is 10 cm out of line with the boundary.
    {
      ring: box(20, 30, 100, 290),
      footprint: [
        [20, 30],
        [100, 30],
        [100, 289],
        [20, 290],
      ] as Point[],
    },
  ]) {
    const layers = recorded([lot]);
    // Not even a street a little off the axis moves them.
    at(layers["street-nodes"], 1).at = [1400, 4];
    expect(placedHouses(layers)).toEqual([lot.footprint]);
  }
});
test("a house that rounding can't put on its lot stays as recorded", () => {
  // The step of 10 cm would run backwards on the line of the front.
  const footprint: Point[] = [
    [0, 0],
    [50, -3],
    [50, -2],
    [100, -5],
    [105, 95],
    [5, 100],
  ];
  const ring: Point[] = [
    [0, 0],
    [100, -5],
    [113, 255],
    [13, 260],
  ];
  expect(placedHouses(recorded([{ ring, footprint }]))).toEqual([footprint]);
});
test("only houses move, and only by what rounding explains", () => {
  const f = turnedAndRounded(straightTown(), 0.3);
  const [lot] = f.layers.parcels;
  if (!lot) throw Error("Missing lot");
  lot.fences = [[at(lot.ring, 2), at(lot.ring, 3)]];
  const path = [at(lot.ring, 0), at(lot.ring, 2)];
  lot.routes = [{ structure: "plain", path, gate: true }];
  const { layers } = align(f.layers);
  expect({ ...layers, structures: [] }).toEqual({
    ...f.layers,
    structures: [],
  });
  for (const [i, s] of layers.structures.entries())
    for (const [k, p] of s.footprint.entries()) {
      const q = at(at(f.layers.structures, i).footprint, k);
      expect(length(sub(p, q))).toBeLessThan(2.9);
    }
});
test("walls on either side of a boundary meet where lots are staggered", () => {
  // Each lot's corner is partway along the side of the one across from it.
  const turn = ([x, y]: Point): Point => {
    const [c, s] = [Math.cos(0.3), Math.sin(0.3)];
    return [Math.round(c * x - s * y), Math.round(s * x + c * y)];
  };
  const lots = [
    { ring: box(0, 0, 80, 200), footprint: box(0, 0, 80, 100) },
    { ring: box(80, -90, 160, 137), footprint: box(80, 10, 160, 120) },
    { ring: box(0, 200, 80, 410), footprint: box(0, 210, 80, 300) },
    { ring: box(80, 137, 160, 371), footprint: box(80, 180, 160, 290) },
  ].map((lot) => ({
    ring: lot.ring.map(turn),
    footprint: lot.footprint.map(turn),
  }));
  for (const order of [
    [0, 1, 2, 3],
    [3, 2, 1, 0],
    [2, 0, 3, 1],
  ]) {
    const houses = placedHouses(recorded(order.map((i) => at(lots, i))));
    const house = (i: number) => at(houses, order.indexOf(i));
    for (const [a, b] of [
      [0, 1],
      [2, 3],
    ] as Point[])
      for (const p of [at(house(b), 0), at(house(b), 3)])
        expect(offLine(house(a), 1, p)).toBeLessThan(1e-6);
  }
});
test("walls meet along a boundary that bends a little", () => {
  const bend: Point = [-37, 125];
  const lots = [
    {
      ring: [[-77, -23], [0, 0], bend, [-76, 249], [-153, 225]] as Point[],
      footprint: [[-77, -23], [0, 0], bend, [-114, 101]] as Point[],
    },
    {
      ring: [[0, 0], [77, 23], [1, 272], [-76, 249], bend] as Point[],
      footprint: [[0, 0], [77, 23], [40, 148], bend] as Point[],
    },
  ];
  for (const order of [lots, lots.toReversed()]) {
    const [a, b] = placedHouses(recorded(order));
    if (!a || !b) throw Error("Missing house");
    const shared = a.filter((p) => b.some((q) => length(sub(p, q)) < 1e-6));
    expect(shared).toHaveLength(2);
  }
});
test("a wall that ends at a sharp corner of its lot stays on the boundary", () => {
  const tip: Point = [100, 30];
  const lots = [
    {
      // The sides meet at 8 degrees.
      ring: [tip, [340, 139], [351, 109]] as Point[],
      footprint: [tip, [340, 139], [351, 109]] as Point[],
    },
    {
      ring: [tip, [67, 103], [307, 212], [340, 139]] as Point[],
      footprint: [tip, [67, 103], [189, 158], [222, 85]] as Point[],
    },
  ];
  const [wedge, house] = placedHouses(recorded(lots));
  if (!wedge || !house) throw Error("Missing house");
  for (const p of [at(house, 0), at(house, 3)])
    expect(offLine(wedge, 0, p)).toBeLessThan(1e-6);
});
test("a lot on a street that bends slightly far away has a full yard", () => {
  const f = turnedAndRounded(
    planned([{ footprint: box(20, 30, 100, 130) }]),
    (17 * Math.PI) / 180,
  );
  const { works } = gets(project(f));
  const [start, end] = f.layers["street-nodes"];
  const [road] = f.layers["street-segments"];
  if (!start || !end || !road) throw Error("Missing street");
  road.via = [end.at];
  end.at = [
    Math.round(end.at[0] + 2000 * Math.cos((17.3 * Math.PI) / 180)),
    Math.round(end.at[1] + 2000 * Math.sin((17.3 * Math.PI) / 180)),
  ];
  expect(works).toContain("sapling");
  expect(gets(project(f)).works).toEqual(works);
});
test("slanted yards that share a well have the same lane to it", () => {
  // A row in the direction (4, 3) has lots that are exact rectangles.
  const exact = Math.atan2(3, 4);
  const straight = planned(
    [0, 1].map(() => ({ footprint: box(20, 30, 100, 130) })),
  );
  straight.layers.water = [{ id: "well", kind: "well", at: [100, 270] }];
  const paths = (f: Fixture) => {
    const { town, notes } = prepared(f);
    expect(notes).toEqual([]);
    return town.parcels?.map((p) => [
      p.use,
      p.routes?.map((r) => [r.well, r.path.length]),
    ]);
  };
  const expected = paths(straight);
  expect(expected?.map((p) => p[0])).toEqual(Array(2).fill("well court"));
  for (const angle of [exact, ...angles.slice(1)])
    expect(paths(turnedAndRounded(straight, angle))).toEqual(expected);
});
test("a surveyed path keeps the wall that it starts on in place", () => {
  const f = turnedAndRounded(
    planned([{ footprint: box(20, 30, 100, 130) }]),
    0,
  );
  const [lot] = f.layers.parcels,
    [house] = f.layers.structures;
  if (!lot || !house) throw Error("Missing house");
  lot.ring = [
    [0, 0],
    [80, 60],
    [-77, 270],
    [-157, 210],
  ];
  house.footprint = [
    [0, 0],
    [64, 48],
    [4, 128],
    [-60, 80],
  ];
  const [moved] = placedHouses(f.layers);
  expect(moved).not.toEqual(house.footprint);
  lot.routes = [
    {
      structure: house.id,
      path: [
        [-28, 104],
        [-58, 144],
      ],
    },
  ];
  expect(placedHouses(f.layers)).toEqual([house.footprint]);
  expect(() => project(f)).not.toThrow();
});

/** Whether the street wall of each house has rights along all of its length. */
const canJetty = (town: Town) =>
  town.sites.map(
    (site) =>
      !!site.streets?.length &&
      site.streets.every(({ edge: e }) => {
        let covered = 0;
        const spans = site.projections?.filter((p) => p.edge === e) ?? [];
        for (const p of spans.toSorted((a, b) => a.start - b.start))
          if (p.start <= covered + 1e-6) covered = Math.max(covered, p.end);
        return covered >= length(edge(site.ring, e)) - 1e-6;
      }),
  );
test("a slanted house keeps its jetty", () => {
  for (const straight of [
    straightTown(),
    ...Object.values(cases).map(planned),
  ]) {
    const expected = canJetty(project(straight));
    for (const angle of angles.slice(1)) {
      const got = canJetty(project(turnedAndRounded(straight, angle)));
      for (const [i, can] of expected.entries())
        if (can) expect(got[i]).toBe(true);
    }
  }
});
test("a house just past a bend keeps its jetty", () => {
  // The lot begins where the street turns by 14 degrees into another.
  const f = planned([{ footprint: box(20, 30, 100, 130) }]);
  const [lot] = f.layers.parcels,
    [house] = f.layers.structures;
  if (!lot || !house) throw Error("Missing house");
  f.layers["street-nodes"] = [
    { id: "west", at: [0, 0] },
    { id: "bend", at: [600, 0] },
    { id: "east", at: [1376, 193] },
  ];
  f.layers["street-segments"] = [
    { id: "road", from: "west", to: "bend", width: 80 },
    { id: "next", from: "bend", to: "east", width: 80 },
  ];
  lot.ring = [
    [697, -17],
    [605, -40],
    [637, -298],
    [760, -269],
  ];
  house.footprint = [
    [697, -17],
    [605, -40],
    [617, -139],
    [721, -114],
  ];
  lot.frontage = [{ along: "next", side: "right", from: 0, to: 90 }];
  house.entrances = [{ along: "next", side: "right", offset: 45 }];
  for (const angle of angles) {
    const turnedBend = turnedAndRounded(f, angle);
    expect(canJetty(project(turnedBend))).toEqual([true]);
    // It ends with the street if the street doesn't go on.
    turnedBend.layers["street-segments"].shift();
    expect(canJetty(project(turnedBend))).toEqual([false]);
  }
});
test("a house on a neighbour's longer side keeps its jetty", () => {
  const straight = planned([{ footprint: box(20, 30, 100, 130) }]);
  // The neighbour reaches further forward, beside the street's edge.
  const [lot] = straight.layers.parcels,
    [house] = straight.layers.structures;
  if (!lot || !house) throw Error("Missing house");
  const across = { ...lot, id: "across", ring: box(100, 0, 180, 400) };
  across.frontage = undefined;
  straight.layers.parcels.push(across);
  for (let degrees = 0; degrees < 360; degrees += 7) {
    const f = turnedAndRounded(straight, (degrees * Math.PI) / 180);
    expect(canJetty(project(f))).toEqual([true]);
  }
});
test("a long slanted row is aligned one house at a time", () => {
  const count = 600;
  const turn = ([x, y]: Point): Point => [
    Math.round(0.8 * x - 0.6 * y),
    Math.round(0.6 * x + 0.8 * y),
  ];
  const lots = Array.from({ length: count }, (_, i) => ({
    ring: box(73 * i, 0, 73 * (i + 1), 260).map(turn),
    footprint: box(73 * i, 0, 73 * (i + 1), 100).map(turn),
  }));
  const houses = placedHouses(recorded(lots));
  for (const [i, house] of houses.slice(1).entries())
    expect(offLine(at(houses, i), 1, at(house, 3))).toBeLessThan(1e-6);
});

test("a side door can use the free part of a wall shared with a neighbour", () => {
  const f = fixture();
  const lot = at(f.layers.parcels, 0),
    house = at(f.layers.structures, 0),
    other = at(f.layers.structures, 1);
  // The neighbour adjoins the front 4 m of the east wall.
  lot.ring = [
    [0, -210],
    [90, -210],
    [90, -70],
    [60, -70],
    [60, -30],
    [0, -30],
  ];
  at(f.layers.parcels, 1).ring = [
    [60, -70],
    [140, -70],
    [140, -30],
    [60, -30],
  ];
  other.footprint = at(f.layers.parcels, 1).ring;
  lot.routes = [
    {
      structure: house.id,
      path: [
        [60, -120],
        [75, -120],
        [75, -210],
      ],
      gate: true,
    },
  ];
  const site = at(project(f).sites, 0);
  expect(site.shared).toEqual([{ edge: 1, start: 8, end: 12, top: 11.5 }]);
  expect(site.courtFaces).toContainEqual({
    edge: 1,
    start: 0,
    end: 8,
    doorOnly: true,
  });
  expect(site.projections?.some((p) => p.edge === 1)).toBe(true);
  at(at(lot.routes, 0).path, 0)[1] = -60;
  at(at(lot.routes, 0).path, 1)[1] = -60;
  expect(() => project(f)).toThrow(
    "left/a: Court door on shared or street wall",
  );
});

test("a mill can project below its floor on the court side in any town", () => {
  const { f } = yard(12, 8);
  const mill = at(f.layers.structures, 0);
  mill.kind = "mill";
  const level = () =>
    project(f).sites[0]?.projections?.find((p) => p.ground !== undefined)
      ?.above;
  expect(level()).toBe(-0.3);
  mill.courtLevel = -0.5;
  expect(level()).toBe(-0.5);
});

function grounds(town: Town) {
  return town.works.flatMap((w) =>
    w.kind === "ground" && "ring" in w ? [w.ring] : [],
  );
}
test("ground surrounds a short river and leaves a confluence open", () => {
  const f = fixture();
  const stream = {
    id: "stream",
    kind: "river" as const,
    line: [
      [300, 100],
      [300, -200],
    ] as [Point, Point],
    width: 40,
  };
  f.layers.water = [stream];
  const covered = (town: Town, p: Point) =>
    grounds(town).filter((ring) => inside(ring, p)).length;
  const short = project(f);
  for (const p of [
    [20.1, 30.2],
    [30, 30],
    [30, -40],
    [50.3, 0.1],
  ] as Point[])
    expect(covered(short, p)).toBeGreaterThan(0);
  expect(covered(short, [30, 0])).toBe(0);
  expect(short.terrain).toHaveLength(2);

  f.layers.water.push({
    id: "brook",
    kind: "river",
    line: [
      [700, -100],
      [300, -50],
    ],
    width: 60,
  });
  const town = project(f);
  for (const p of [
    [30, 0],
    [30, -6],
    [30, -15],
    [50, -7.5],
  ] as Point[])
    expect(covered(town, p)).toBe(0);
  // The brook has no end wall where it meets the stream.
  expect(town.terrain).toHaveLength(3);
  const total = grounds(town).reduce((sum, ring) => sum + area(ring), 0);
  expect(total).toBeGreaterThan(0);
});

test("a pond fills its own outline", () => {
  const pond: Point[] = [
    [0, 0],
    [10, 0],
    [10, 4],
    [6, 4],
    [5, 9],
    [0, 9],
  ];
  for (const ring of [pond, pond.slice().reverse(), pond.slice(0, 3)]) {
    const water = empty();
    pool(water, ring, -0.2);
    let total = 0;
    for (let i = 0; i < water.index.length; i += 3) {
      const corners = [0, 1, 2].map((k): Point => {
        const p = 3 * (water.index[i + k] ?? 0);
        return [water.position[p] ?? 0, -(water.position[p + 2] ?? 0)];
      });
      total += area(corners);
    }
    expect(total).toBeCloseTo(Math.abs(area(ring)));
    expect(Math.max(...water.uv.filter((_, i) => i % 2))).toBeLessThan(0.75);
  }
  const pkg = catalogue();
  pkg.materials.surfaces.water = {} as (typeof pkg.materials.surfaces)[string];
  const town: Town = {
    city: "town",
    ruleset: "france",
    sites: [],
    reservations: [],
    works: [{ id: "pond", kind: "water", ring: pond, height: -0.2 }],
  };
  const { buffers } = drawTown(pkg, town);
  expect(buffers.get("ground")).toBeUndefined();
  expect(buffers.get("water")?.position[1]).toBe(-0.2);
});

test("fences leave a gap at a street door", () => {
  const f = structuredClone(weavers);
  at(f.layers.parcels, 0).fences?.push([
    [-210, 30],
    [-140, 30],
  ]);
  const panels = placed(project(f), "fence").filter(
    (w) => w.position[1] === 3 && w.position[0] < -10,
  );
  expect(panels.length).toBeGreaterThan(1);
  for (const w of panels)
    expect(
      Math.abs(w.position[0] + 19) - (w.scale?.[0] ?? 1),
    ).toBeGreaterThanOrEqual(0.76 - 1e-6);
});

test("the last step from a route to the rim of its well stays clear", () => {
  const f = structuredClone(weavers);
  const lot = at(f.layers.parcels, 0);
  at(lot.routes ?? [], 0).path = [
    [-160, 130],
    [-160, 166],
    [-190, 166],
  ];
  lot.fences?.push([
    [-200, 175],
    [-180, 175],
  ]);
  lot.points?.push({ kind: "herbs", at: [-193, 176] });
  const town = project(f, { herbs: clearance(0.2) });
  for (const w of placed(town, "fence").filter((w) => w.position[1] === 17.5))
    expect(
      Math.abs(w.position[0] + 19) - (w.scale?.[0] ?? 1),
    ).toBeGreaterThanOrEqual(0.76 - 1e-6);
  // The other bed is away from the path.
  expect(placed(town, "herbs").map((w) => w.position[0])).toEqual([-11]);
});

test("outdoor works give way to a path", () => {
  const f = structuredClone(weavers);
  const names = ["reeds", "ditch", "field-hay"];
  f.works = names.flatMap((part) =>
    [-9, 40].map((x) => ({
      id: `${part}${x}`,
      kind: "decoration",
      part,
      position: [x, 14.5, 0] as [number, number, number],
      axis: [1, 0] as Point,
    })),
  );
  expect(placed(project(f), ...names).map((w) => w.position[0])).toEqual([
    40, 40, 40,
  ]);
});

test("a side passage must have its full width at an inside corner", () => {
  const f = structuredClone(weavers);
  at(at(f.layers.parcels, 0).routes ?? [], 1).path = [
    [-90, 130],
    [-90, 145],
    [-33, 145],
    [-33, 60],
    [-45, 60],
    [-45, 30],
  ];
  expect(() => project(f)).toThrow("close/dyer: Path leaves parcel");
});

test("a surveyed gate that doesn't fit is refused by lot", () => {
  const f = fixture();
  const lot = at(f.layers.parcels, 0);
  const route = {
    structure: "a",
    path: [
      [30, -150],
      [30, -210],
    ] as Point[],
    gate: true,
  };
  lot.routes = [route];
  expect(project(f).parcels?.[0]?.routes?.[0]?.gate).toEqual([3, -21]);
  lot.ring[0] = [0, -260];
  route.path[1] = [30, -235];
  expect(() => project(f)).toThrow("left/a: Oblique gate too narrow");
  route.path = [
    [30, -150],
    [30, -200],
  ];
  expect(() => project(f)).toThrow("left/a: Gate outside parcel");
});

test("no generated lot stops a town from being prepared", () => {
  let lots = 0,
    yards = 0,
    connected = 0;
  const fences: ([Point, Point][] | undefined)[] = [undefined];
  for (const width of [3.5, 5, 6.3, 8, 12])
    for (const depth of [0.4, 2, 4, 6, 9, 18]) {
      const w = width,
        d = depth;
      const rears: Point[][] = [
        [
          [0, 0],
          [w, 0],
        ],
        [
          [0, 0],
          [w / 2, 0],
          [w, 0],
        ],
        [
          [0, 0],
          [w, Math.min(1, d / 4)],
        ],
        [
          [0, d * 0.6],
          [w, 0],
        ],
        [
          [0, 0],
          [w / 2, d / 3],
          [w, 0],
        ],
        [
          [0, 0],
          [w * 0.6, 0],
          [w * 0.6, d / 2],
          [w, d / 2],
        ],
      ];
      const places: Point[][] = [
        [],
        [[w / 2, d - 1.3]],
        [[w / 2, d - 2]],
        [[w / 2 + 1.8, d - 2.6]],
        [[w / 2, d / 2]],
        [[1.5, 2]],
        [[w / 2, 0]],
        [[0, 0]],
        [[w + 1, 1]],
        [
          [w / 2, d - 3],
          [w / 2 + 1, 1],
        ],
      ];
      const box = (x: number, y: number, u: number, v: number): Point[] => [
        [x, y],
        [u, y],
        [u, v],
        [x, v],
      ];
      const others: Point[][][] = [[]];
      if (d >= 6)
        others.push(
          [box(0, 1, w, 3)],
          [box(w / 2 + 0.3, 1, w, d - 1)],
          [box(0, d - 3, w * 0.4, d - 0.5)],
        );
      fences[1] = [
        [
          [0, 0],
          [w, 0],
        ],
        [
          [0, d],
          [0, 0],
        ],
      ];
      fences[2] = [
        [
          [0, d / 2],
          [w / 2, d / 2],
        ],
      ];
      for (const rear of rears)
        for (const wells of places)
          for (const buildings of others) {
            // Surveys cannot put a well against a wall.
            const walls = [box(0, d, w, d + 12), ...buildings];
            if (
              wells.some(([x, y]) =>
                walls.some((ring) => {
                  const [a, , c] = ring;
                  if (!a || !c) return false;
                  const dx = Math.max(a[0] - x, 0, x - c[0]),
                    dy = Math.max(a[1] - y, 0, y - c[1]);
                  return Math.hypot(dx, dy) < 1.4;
                }),
              )
            )
              continue;
            const { f } = yard(w, d, {
              rear,
              wells,
              buildings,
              fences: fences[lots % fences.length],
            });
            try {
              const { town, notes } = prepared(f);
              expectClear(town);
              expectGatesInFences(town);
              if (!at(f.layers.parcels, 0).fences)
                yards += expectEnclosed(town);
              expectWells(town, notes);
              if (lots % 7 === 0)
                expectSameLayout(f, town, at([0.3, Math.PI / 4, 2.5], lots));
              if (town.parcels?.[0]?.routes?.length) connected++;
            } catch (e) {
              throw Error(
                `${e}: ${JSON.stringify({ w, d, rear, wells, buildings })}`,
              );
            }
            lots++;
          }
    }
  expect(lots).toBeGreaterThan(500);
  expect(yards).toBeGreaterThan(50);
  expect(connected / lots).toBeGreaterThan(0.75);
});

test("neighbouring lots keep the same rules in any arrangement", () => {
  const shapes = [
    { width: 6, depth: 8 },
    { width: 8, depth: 12 },
    { width: 5, depth: 6 },
    { width: 8, depth: 16, barn: true },
    { width: 7, depth: 9, rear: 1.5 },
    { width: 3.5, depth: 5 },
    { width: 9, depth: 10, aside: 3 },
    { width: 8, depth: 13, cottage: true },
    { width: 9, depth: 14, rear: 2, cottage: true },
  ];
  const wells: Point[][] = [
    [[6, -1.5]],
    [[9, -1.7]],
    [[4, -3]],
    [
      [2, 2.5],
      [9, 1],
    ],
    [],
    [[6, 0]],
    [[4, 2]],
    [[7, 2]],
    [[9, 3.4]],
    [[10, 5]],
    [
      [3, 1],
      [12, 2.5],
    ],
  ];
  let reached = 0;
  for (const [i, a] of shapes.entries())
    for (const [j, b] of shapes.entries())
      for (const [k, places] of wells.entries()) {
        if ((i + j + k) % 3) continue;
        const c = at(shapes, i + 2 * j + k);
        const { f } = terrace([a, b, c], places);
        let town: Town;
        try {
          const result = prepared(f);
          town = result.town;
          expectClear(town);
          expectGatesInFences(town);
          expectEnclosed(town);
          expectWells(town, result.notes);
          if ((i + j + k) % 5 === 0)
            expectSameLayout(f, town, at([Math.PI / 4, 1, -2], i + k));
        } catch (e) {
          if (`${e}`.includes(" overlaps ")) continue;
          throw Error(`${e}: ${JSON.stringify({ a, b, c, places })}`);
        }
        for (const lot of town.parcels ?? [])
          if (lot.routes?.some((r) => r.well)) reached++;
      }
  expect(reached).toBeGreaterThan(100);
});

test("a private yard has its fences whatever its route", () => {
  for (const rear of [0, 1.5]) {
    const make = () => terrace([{ width: 8, depth: 10, rear }]).f;
    const route = (f: Fixture, x: number, gate?: boolean) => {
      const y = -230 + 10 * (rear - (rear * x) / 80);
      at(f.layers.parcels, 0).routes = [
        {
          structure: "house-0",
          path: [
            [x, -130],
            [x, y],
          ],
          gate,
        },
      ];
      return f;
    };
    const blocked = make();
    at(blocked.layers.parcels, 0).ring[0] = [0, -230];
    blocked.layers.water = [{ id: "well", kind: "well", at: [40, -144] }];
    blocked.seeds.barn = 3;
    blocked.layers.structures.push({
      id: "barn",
      parcel: "lot-0",
      kind: "barn",
      height: 400,
      footprint: [
        [0, -190],
        [80, -190],
        [80, -160],
        [0, -160],
      ],
    });
    for (const f of [
      make(),
      route(make(), 40, true),
      route(make(), 24, true),
      route(make(), 40),
      blocked,
    ]) {
      const { town } = prepared(f);
      expect(town.parcels?.[0]?.use).toBe("yard");
      expect(expectEnclosed(town)).toBe(1);
      expectGatesInFences(town);
      expectClear(town);
      const total = panels(town).reduce(
        (n, { a, b }) => n + length(sub(a, b)),
        0,
      );
      expect(total).toBeGreaterThan(18);
    }
  }
});

test("a private yard keeps its fences and beds around its own well", () => {
  const { f } = yard(8, 12, { wells: [[4, 5]] });
  const { town } = prepared(f);
  expect(town.parcels?.[0]?.use).toBe("yard");
  expect(town.parcels?.[0]?.routes?.[0]?.well).toBe("well-0");
  expect(expectEnclosed(town)).toBe(1);
  expect(placed(town, "vegetables", "beans", "herbs").length).toBe(1);
});

test("an outbuilding doesn't make a yard shared", () => {
  const { f } = terrace([{ width: 8, depth: 18, barn: true }]);
  const { town } = prepared(f);
  expect(town.parcels?.[0]?.use).toBe("yard");
  expect(placed(town, "gate-foot")).toHaveLength(1);
  expect(expectEnclosed(town)).toBe(1);
  at(f.layers.structures, 1).kind = "cottage";
  expect(project(f).parcels?.[0]?.use).toBe("shared yard");
});

test("neighbours reach a shared well along one lane line", () => {
  // Near the common side, then behind the first door.
  for (const [width, well] of [
    [8, [6, 2]],
    [6, [3, 2]],
  ] as [number, Point][]) {
    const lot = { width, depth: 10 };
    const { f, local } = terrace([lot, lot], [well]);
    const { town, notes } = prepared(f);
    expect(notes).toEqual([]);
    const routes = town.parcels?.flatMap((l) => l.routes ?? []) ?? [];
    expect(routes.map((r) => r.well)).toEqual(["well-0", "well-0"]);
    for (const { path } of routes)
      expect(local(at(path, 1))[1]).toBeCloseTo(3.83);
    // The earth reaches the far side of the lane.
    const lane = town.works.find(
      (w) => "ring" in w && w.kind === "earth" && w.height === -0.006,
    );
    if (!lane || !("ring" in lane)) throw Error("Missing lane");
    expect(Math.max(...lane.ring.map((p) => local(p)[1]))).toBeCloseTo(4.4);
    expectClear(town);
  }
});

test("a surveyed object is left out only if it blocks a path", () => {
  const { f, local } = yard(8, 8, { wells: [[1.5, 2]] });
  const lot = at(f.layers.parcels, 0);
  const point = (kind: string, x: number, y: number) => ({
    kind,
    at: [x * 10, (y - 23) * 10] as Point,
  });
  lot.points = [
    point("trough", 6, 3.8),
    point("trough", 3.5, 1.4),
    point("sapling", 7.2, 6.5),
  ];
  const { town, notes } = prepared(f, {
    trough: clearance(1.04, 0.29),
    sapling: clearance(0.95),
  });
  expect(
    placed(town, "trough", "sapling").map((w) => [w.part, ...local(middle(w))]),
  ).toEqual([
    ["trough", 3.5, expect.closeTo(1.4)],
    ["sapling", expect.closeTo(7.2), expect.closeTo(6.5)],
  ]);
  expect(notes).toEqual([
    "left: trough at 60, -192 left out: blocks a path",
    "left: sapling at 72, -165 overlaps a fence",
  ]);
});

test("fences beside a path stay, or the path is refused as too close", () => {
  const f = structuredClone(weavers);
  const lot = at(f.layers.parcels, 0);
  const beside = (x: number) => {
    lot.fences = [
      [
        [-60, 30],
        [-30, 30],
      ],
      [
        [-45 - x, 40],
        [-45 - x, 120],
      ],
      [
        [-45 + x, 40],
        [-45 + x, 120],
      ],
    ];
    return f;
  };
  expect(() => project(beside(6.5))).toThrow(
    "close/dyer: Path too close to fence",
  );
  const town = project(beside(7));
  const sides = panels(town).filter(({ a, b }) => Math.abs(a[0] - b[0]) < 1e-6);
  expect(sides.reduce((n, { a, b }) => n + length(sub(a, b)), 0)).toBeCloseTo(
    16,
  );
});

test("a surveyed gate needs a fence", () => {
  const f = structuredClone(weavers);
  const lot = at(f.layers.parcels, 0);
  lot.fences?.shift();
  expect(() => project(f)).toThrow("close/dyer: Gate has no fence");
  // Without surveyed fences, one is inferred on the side with the gate.
  delete lot.fences;
  const town = project(f);
  expect(placed(town, "gate-foot")).toHaveLength(1);
  expectGatesInFences(town);
});

test("a surveyed route with a tight bend fits at any angle", () => {
  const f = structuredClone(weavers);
  const r = at(at(f.layers.parcels, 0).routes ?? [], 1);
  r.path = [
    [-90, 130],
    [-90, 136],
    [-45, 136],
    [-45, 30],
  ];
  for (const angle of [0, 0.3, Math.PI / 4, 1, 2.5])
    expectSameLayout(f, project(f), angle);
});

type Reach = { line: [Point, Point]; width: number; level?: number };
// Two rivers, and the point where they meet in metres.
function meetings() {
  const first: Reach = {
    line: [
      [0, 0],
      [300, 0],
    ],
    width: 60,
  };
  const list: { name: string; reaches: [Reach, Reach]; at: Point }[] = [
    {
      name: "stream and brook",
      reaches: [
        {
          line: [
            [-420, -300],
            [-420, 500],
          ],
          width: 80,
        },
        {
          line: [
            [300, 400],
            [-420, 330],
          ],
          width: 50,
        },
      ],
      at: [-42, 33],
    },
    {
      name: "crossing",
      reaches: [
        first,
        {
          line: [
            [150, -200],
            [170, 200],
          ],
          width: 80,
        },
      ],
      at: [16, 0],
    },
  ];
  // Join a second river to the end or the middle of the first.
  for (const x of [150, 300])
    for (const width of [40, 60, 90])
      for (const degrees of [0, 20, 45, 70, 90, 115, 150]) {
        if (x === 150 && !degrees) continue;
        const angle = (degrees * Math.PI) / 180;
        const start: Point = [x, 0];
        const end = move(start, [Math.cos(angle), Math.sin(angle)], 300);
        list.push({
          name: `${width} wide at ${degrees} degrees from ${x}`,
          reaches: [first, { line: [start, end], width }],
          at: [x / 10, 0],
        });
      }
  // Repeat with one river lower than the other, taking turns.
  return list.flatMap((m, i) => {
    const [a, b] = m.reaches;
    return [
      m,
      ...[
        [-1, -5.95],
        [-2.5, -1],
      ]
        .slice(i % 2, (i % 2) + 1)
        .map(([p, q]) => ({
          ...m,
          name: `${m.name}, at ${p} and ${q}`,
          reaches: [
            { ...a, level: p },
            { ...b, level: q },
          ] as [Reach, Reach],
        })),
    ];
  });
}
function channelsOf(reaches: Reach[]) {
  const f = fixture();
  f.layers.structures = [];
  f.layers.water = reaches.map((r, i) => ({
    id: `river-${i}`,
    kind: "river",
    ...r,
  }));
  const town = project(f);
  const channels = town.works.flatMap((w) =>
    "ring" in w && w.banks ? [{ ring: w.ring, level: w.height }] : [],
  );
  return { town, channels };
}

test("banks and water have no holes where channels meet", () => {
  for (const { name, reaches, at: centre } of meetings()) {
    const { channels } = channelsOf(reaches);
    const water = empty(),
      ground = empty();
    for (const c of channels) river(water, ground, c, channels);
    const triangles = (out: typeof water) =>
      Array.from({ length: out.index.length / 3 }, (_, i) =>
        [0, 1, 2].map((k) => {
          const p = 3 * (out.index[3 * i + k] ?? 0);
          return {
            p: [out.position[p] ?? 0, -(out.position[p + 2] ?? 0)] as Point,
            z: out.position[p + 1] ?? 0,
          };
        }),
      );
    const slopes = triangles(ground),
      sheets = triangles(water);
    for (const t of slopes)
      expect(area(t.map((v) => v.p))).toBeGreaterThan(-1e-9);
    const holes: Point[] = [];
    let overlaps = 0;
    for (let x = -11.0317; x < 11; x += 0.7131)
      for (let y = -11.0713; y < 11; y += 0.6719) {
        const p = move(centre, [x, y], 1);
        const heights = channels.flatMap((c) => {
          if (!inside(c.ring, p)) return [];
          const bank = banks(c).find((b) => inside(b.ring, p));
          return [bank ? bank.height(p) : c.level];
        });
        if (heights.length > 1) overlaps++;
        const level = (list: typeof slopes) =>
          list.flatMap((t) => {
            const [u, v, w] = t;
            if (!u || !v || !w) return [];
            const ring = t.map((v) => v.p);
            if (!inside(ring, p, false)) return [];
            const total = area(ring);
            return [
              (area([p, v.p, w.p]) * u.z +
                area([u.p, p, w.p]) * v.z +
                area([u.p, v.p, p]) * w.z) /
                total,
            ];
          });
        const land = level(slopes),
          sea = level(sheets);
        // The lowest profile is the only surface to be seen from above.
        const low = Math.min(...heights);
        const wet = channels.some((c) => Math.abs(c.level - low) < 1e-6);
        const top = Math.max(...land, ...sea);
        if (
          !heights.length
            ? land.length + sea.length
            : Math.abs(top - low) > 1e-6 ||
              land.length !== (wet ? 0 : 1) ||
              new Set(sea).size !== sea.length
        )
          holes.push(p);
      }
    expect({ name, holes }).toEqual({ name, holes: [] });
    if (!name.includes(" 0 degrees")) expect(overlaps).toBeGreaterThan(0);
  }
});

test("ground above the water at the end of a channel has a wall down to it", () => {
  for (const { name, reaches } of meetings()) {
    const { town, channels } = channelsOf(reaches);
    const gaps: Point[] = [];
    for (const [i, c] of channels.entries()) {
      const other = at(channels, i + 1);
      const ground = (river: typeof c, p: Point) => {
        if (!inside(river.ring, p)) return -0.04;
        const bank = banks(river).find((b) => inside(b.ring, p));
        return bank ? bank.height(p) : river.level;
      };
      for (const [a, b] of [
        [at(c.ring, 0), at(c.ring, 3)],
        [at(c.ring, 1), at(c.ring, 2)],
      ] as const)
        for (let t = 0.0313; t < 1; t += 0.0471) {
          const p = move(a, sub(b, a), t);
          let top = c.level;
          for (const wall of town.terrain ?? []) {
            const [u, v] = [wall.a, wall.b].map((s) => s[1]);
            if (!u || !v || !on([u[0], u[1]], [v[0], v[1]], p)) continue;
            const d = sub([v[0], v[1]], [u[0], u[1]]);
            const k = dot(sub(p, [u[0], u[1]]), d) / dot(d, d);
            top = Math.max(top, u[2] + (v[2] - u[2]) * k);
          }
          // Two ends can meet in one plane, where the wall of either river
          // reaches the higher bank.
          const beyond = ground(other, p),
            highest = Math.max(beyond, ground(c, p));
          if (top < beyond - 1e-3 || top > highest + 1e-3) gaps.push(p);
        }
    }
    expect({ name, gaps }).toEqual({ name, gaps: [] });
  }
});

test("planting on open land leaves its paths clear", () => {
  const plants = {
    garden: ["vegetables", "herbs", "fruit-tree"],
    farmyard: ["hay-cart", "trough", "horse"],
    green: ["sapling"],
    field: ["field-winter"],
  };
  for (const [use, names] of Object.entries(plants)) {
    const { f } = terrace([
      { width: 12, depth: 16 },
      { width: 12, depth: 16 },
    ]);
    f.layers.structures.pop();
    at(f.layers.parcels, 1).use = use;
    const town = project(f);
    const items = placed(town, ...names).filter((w) => w.position[0] > 12);
    expect(new Set(items.map((w) => w.part))).toEqual(new Set(names));
    if (use === "garden")
      for (const w of items)
        expect(Math.abs(w.position[0] - 18)).toBeGreaterThan(0.75);
    expectClear(town);
  }
});

test("a house with a wing has one layout wherever its footprint begins", () => {
  const { f } = terrace([{ width: 9, depth: 12 }]);
  const house = at(f.layers.structures, 0);
  // The wing reaches 5 m into the yard on one side.
  const [a, , c, d] = house.footprint;
  if (!a || !c || !d) throw Error("Missing corners");
  const ring: Point[] = [
    [a[0], a[1] - 50],
    [a[0] + 40, a[1] - 50],
    [a[0] + 40, a[1]],
    [c[0], a[1]],
    c,
    d,
  ];
  let first: string | undefined;
  for (let i = 0; i < ring.length; i++) {
    house.footprint = [...ring.slice(i), ...ring.slice(0, i)];
    const { town } = prepared(f);
    expect(expectEnclosed(town)).toBe(1);
    expectClear(town);
    expectGatesInFences(town);
    const layout = JSON.stringify([town.works, town.parcels]);
    first ??= layout;
    expect(layout).toBe(first);
  }
});

test("each back-to-back plot has its own gate in the common fence", () => {
  const rows = [
    [
      { width: 9, depth: 8, aside: 3 },
      { width: 3.5, depth: 6 },
    ],
    [
      { width: 3.5, depth: 7 },
      { width: 9, depth: 9, aside: 2 },
    ],
    [
      { width: 8, depth: 8 },
      { width: 4.5, depth: 6, aside: 1 },
    ],
    [{ width: 12.5, depth: 7, aside: 4, cottage: true }],
  ];
  let gates = 0;
  for (const a of rows)
    for (const b of rows) {
      const f = backToBack(terrace(a).f, terrace(b).f);
      for (let i = 0; i < 2; i++) {
        const { town } = prepared(f);
        expectClear(town);
        expectGatesInFences(town);
        expectEnclosed(town);
        gates += placed(town, "gate-foot").length;
        f.layers.parcels.reverse();
      }
    }
  expect(gates).toBeGreaterThan(80);
});

test("a yard reaches its own well, or one just behind it", () => {
  const cases: [number, Point[], string | undefined][] = [
    [
      8,
      [
        [2, 2.5],
        [9, 1],
      ],
      "well-0",
    ],
    [6, [[3, -1.5]], "well-0"],
    [6, [[3, -1.75]], "well-0"],
    [6, [[3, -1.9]], undefined],
  ];
  for (const [width, wells, expected] of cases) {
    const lot = { width, depth: 10 };
    const { town } = prepared(terrace([lot, lot], wells).f);
    const route = town.parcels?.[0]?.routes?.[0];
    expect(route?.well).toBe(expected);
    // A yard out of reach of the well keeps its rear gate.
    if (!expected) expect(route?.gate).toBeDefined();
    expectClear(town);
  }
});

test("a yard with two dwellings is fenced like a private one", () => {
  const { f } = terrace([{ width: 8, depth: 14, cottage: true }]);
  const { town } = prepared(f);
  expect(town.parcels?.[0]?.use).toBe("shared yard");
  expect(expectEnclosed(town)).toBe(1);
  expect(placed(town, "gate-foot")).toHaveLength(1);
});

test("the bench beside a well keeps clear of a side fence", () => {
  const lot = { width: 8, depth: 12 };
  const { town } = prepared(terrace([lot, lot], [[8, 5]]).f);
  expect(town.parcels?.map((l) => l.use)).toEqual(["yard", "yard"]);
  expectClear(town);
});

test("planting keeps clear of a surveyed fence", () => {
  const { f } = yard(8, 18, {
    fences: [
      [
        [0, 12],
        [8, 12],
      ],
    ],
  });
  const { town } = prepared(f);
  expect(placed(town, "fence").length).toBeGreaterThan(1);
  expect(placed(town, "vegetables", "beans", "herbs").length).toBe(1);
  expectClear(town);
});

test("a surveyed route can reach a well beyond its own boundary", () => {
  const lot = { width: 8, depth: 10 };
  const { f } = terrace([lot, lot], [[8.5, 5]]);
  const y = (v: number) => (v - 23) * 10;
  at(f.layers.parcels, 0).routes = [
    {
      structure: "house-0",
      path: [
        [40, y(10)],
        [40, y(5)],
        [65, y(5)],
      ],
      well: "well-0",
    },
  ];
  expect(project(f).parcels?.[0]?.routes?.[0]?.well).toBe("well-0");
  at(at(at(f.layers.parcels, 0).routes ?? [], 0).path, 2)[0] = 50;
  expect(() => project(f)).toThrow("lot-0/house-0: Unreachable well");
});

test("a side door can project beside a street on the same wall", () => {
  const f = fixture();
  const lot = at(f.layers.parcels, 0);
  f.layers.parcels = [lot];
  f.layers.structures = [at(f.layers.structures, 0)];
  f.layers["street-nodes"].push(
    { id: "start", at: [130, -80] },
    { id: "end", at: [130, 0] },
  );
  f.layers["street-segments"].push({
    id: "side",
    from: "start",
    to: "end",
    width: 40,
  });
  lot.ring = [
    [0, -210],
    [110, -210],
    [110, -30],
    [0, -30],
  ];
  lot.frontage?.push({ along: "side", side: "left", from: 0, to: 50 });
  lot.routes = [
    {
      structure: "a",
      path: [
        [60, -130],
        [80, -130],
        [80, -210],
      ],
    },
  ];
  const site = at(project(f).sites, 0);
  const street = site.streets?.find((s) => s.edge === 1);
  expect(street).toBeDefined();
  // The door is 2 m along the wall, away from the street.
  const rights = site.projections?.filter(
    (p) => p.edge === 1 && p.start <= 2 && p.end >= 2,
  );
  expect(rights).toHaveLength(1);
  expect(rights?.[0]?.distance).toEqual([1.5, 1.5]);
});

test("a surveyed awning can hang over a path", () => {
  const f = structuredClone(weavers);
  at(f.layers.parcels, 0).points = [
    { kind: "awning", at: [-45, 80] },
    { kind: "bench", at: [-45, 80] },
  ];
  const { town, notes } = prepared(f);
  expect(placed(town, "awning")).toHaveLength(1);
  expect(placed(town, "bench")).toHaveLength(0);
  expect(notes).toEqual(["close: bench at -45, 80 left out: blocks a path"]);
});

test("the default view shows the town and not the ends of its river", () => {
  const f = fixture();
  f.layers.fortifications = [];
  const near = project(f);
  f.layers.water = [
    {
      id: "river",
      kind: "river",
      line: [
        [-15000, 500],
        [15000, 500],
      ],
      width: 90,
    },
  ];
  const town = project(f);
  expect(town.views).toEqual(near.views);
  const xs = grounds(town).flatMap((ring) => ring.map((p) => p[0]));
  expect(Math.max(...xs)).toBeGreaterThan(1500);
});

test("the ground opens around a pond with sides down to the water", () => {
  const f = fixture();
  const ring: Point[] = [
    [20, 10],
    [30, 10],
    [30, 14],
    [26, 14],
    [25, 19],
    [20, 19],
  ];
  for (const outline of [ring, ring.slice().reverse()])
    for (const height of [-0.2, 0.01]) {
      f.works = [{ id: "pond", kind: "water", ring: outline, height }];
      const town = project(f);
      const covered = (p: Point) => grounds(town).some((g) => inside(g, p));
      const below = height < 0;
      expect(town.terrain).toHaveLength(below ? 6 : 1);
      if (!below) continue;
      expect(covered([22.1, 16.3])).toBe(false);
      expect(covered([28.3, 12.1])).toBe(false);
      expect(covered([28.3, 16.3])).toBe(true);
      expect(covered([18.7, 12.1])).toBe(true);
      for (const { a, b } of town.terrain ?? [])
        expect([a, b].map((c) => c.map((p) => p[2]))).toEqual([
          [height, -0.04],
          [height, -0.04],
        ]);
    }
});

test("a pond in a yard is open to view and has nothing planted in it", () => {
  const { f } = yard(8, 18);
  // The pond lies on the usual place for the fruit tree.
  const ring: Point[] = [
    [0.4, -26],
    [2.6, -26],
    [2.6, -23],
    [1.6, -23],
    [1.6, -21],
    [0.4, -21],
  ];
  f.works = [{ id: "pond", kind: "water", ring, height: -0.2 }];
  const { town } = prepared(f);
  const covers = (p: Point) =>
    town.works.filter(
      (w) => "ring" in w && w.kind !== "water" && inside(w.ring, p),
    ).length;
  expect(covers([1.1, -21.7])).toBe(0);
  expect(covers([2.1, -24.3])).toBe(0);
  expect(covers([2.1, -21.7])).toBe(1);
  for (const w of placed(town, "fruit-tree", "vegetables", "beans", "herbs"))
    expect(
      overlap(footprint(undefined, w.part ?? "", middle(w), w.axis), ring),
    ).toBe(false);
});

test("a town's finishes reach its buildings, and one the tileset lacks is ignored", () => {
  expect(project(fixture()).finishes).toBeUndefined();
  const pkg = catalogue();
  const surface = {
    colour: [1, 1, 1],
    roughness: 1,
    metalness: 0,
    emissive: [0, 0, 0],
    strength: 0,
    opacity: 1,
    cutoff: 0,
    alpha: "opaque",
    wrap: "repeat",
    repeat: [2, 2],
  } as Package["materials"]["surfaces"][string];
  for (const name of ["plaster", "white", "ochre", "tile", "earth"])
    pkg.materials.surfaces[name] = surface;
  const names = ["white", "ochre"];
  pkg.library = {
    finishes: Object.fromEntries(
      names.map((name) => [name, { surfaces: { plaster: name } }]),
    ),
  };
  pkg.buildings = {
    house: [
      {
        layout: "single",
        storeys: [{ support: "wall", surface: "plaster", height: [2, 12] }],
        roof: { family: "flat", surface: "tile" },
        finishes: names.map((finish) => ({ finish })),
      },
    ],
  };
  for (const [index, name] of names.entries()) {
    const f = fixture();
    f.layers.finishes = [
      { id: "none", finish: names[1 - index] ?? "", factor: 0 },
      { id: "gone", finish: "umber", factor: 1000 },
    ];
    const town = project(f);
    expect(town.finishes).toEqual({ [names[1 - index] ?? ""]: 0, umber: 1000 });
    expect(unknownFinishes(pkg, town.finishes)).toEqual(["umber"]);
    const { buffers } = drawTown(pkg, { ...town, works: [] }, "near");
    expect(buffers.has(name)).toBe(true);
    expect(buffers.has(names[1 - index] ?? "")).toBe(false);
  }
});

test("a building starts with the band it was built for", () => {
  const f = fixture();
  f.bands = { [at(f.layers.structures, 0).id]: "rich" };
  const [first, ...others] = project(f).sites;
  expect(first).toMatchObject({ wealthBand: "rich" });
  expect(others.length).toBeGreaterThan(0);
  for (const site of others) expect(site.wealthBand).toBeUndefined();
});
