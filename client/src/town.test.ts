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
