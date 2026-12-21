import { DirectionalLight, Vector3 } from "three";
import { followSun } from "./scene";
import { riverside } from "./terrain";
import { selectDetail, selectIndices } from "./detail";
import { terrainStrip } from "./geometry";
import { test, expect } from "bun:test";
import type { Mesh, Site } from "./buildings";
import { project, type Fixture } from "./project";
import { locateWorks, type Town, type Package } from "./town";
import { appendMesh, drawTown, empty, river } from "./geometry";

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
  river(
    water,
    ground,
    [
      [0, 0],
      [100, 0],
      [100, 56],
      [0, 56],
    ],
    -5.95,
  );
  expect(ground.position.filter((_, i) => i % 3 === 1)).toEqual([
    -0.04, -5.95, -0.04, -5.95, -0.04, -5.95, -0.04, -5.95,
  ]);
  expect(ground.index).toHaveLength(12);
  expect(Math.max(...water.uv.filter((_, i) => i % 2))).toBeLessThan(0.75);
});

test("fallback drawings preserve world coordinates alongside paving and river surfaces", () => {
  const f = fixture();
  f.layers.fortifications = [];
  f.layers.water = [
    {
      id: "river",
      kind: "river",
      line: [
        [-100, -620],
        [100, -620],
      ],
      width: 560,
    },
  ];
  const pkg = catalogue();
  pkg.works.paving = { draw: { operation: "cover", surface: "street" } };
  for (const name of ["street", "stone", "tile", "ground", "water"]) {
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
  f.city = "french-market-town";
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
  const town = project(fixture()),
    mill = town.sites[0];
  if (!mill) throw Error("Missing site");
  mill.id = "mill";
  riverside(town);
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
