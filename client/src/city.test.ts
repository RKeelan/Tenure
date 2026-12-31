import { expect, test } from "bun:test";
import { join } from "node:path";
import { bounds } from "./access";
import type { Point } from "./buildings";
import { area, at } from "./buildings/geometry";
import {
  fortificationBlocks,
  readCity,
  visualSeeds,
  waterBlocks,
  type Water,
} from "./city";
import { drawTown } from "./geometry";
import { france, project } from "./project";
import { readTileset } from "./tileset";
import type { Finish, Package } from "./town";
import { imperialRome } from "./towns/rome";

test("a structure's visual seed is the one that the Rust code gives it", () => {
  // The example in docs/specs/presentation.md.
  const structures = [{ id: "house-17" }];
  expect(visualSeeds("town", structures)).toEqual({ "house-17": 517742415 });
});

test("a checked-in city is read from its authored layers", async () => {
  const city = await readCity("imperial-rome");
  expect(city.structures).toHaveLength(93);
  expect(city.parcels).toHaveLength(96);
  expect(city["street-segments"]).toHaveLength(28);
  expect(city.fortifications).toHaveLength(16);
  expect(city.water).toHaveLength(18);
  expect(city.structures.find((s) => s.id === "forum-ground")).toMatchObject({
    kind: "market-place",
    parcel: "forum",
  });
  await expect(readCity("atlantis")).rejects.toThrow("atlantis");
});

const box = (x0: number, y0: number, x1: number, y1: number): Point[] => [
  [x0, y0],
  [x1, y0],
  [x1, y1],
  [x0, y1],
];

test("a wall stops at the two towers of its gate", () => {
  const blocks = fortificationBlocks([
    {
      id: "wall",
      kind: "town-wall",
      width: 20,
      line: [
        [0, 0],
        [0, 1000],
      ],
    },
    {
      id: "gate",
      kind: "gate",
      on: { along: "wall", side: "centre", offset: 400 },
    },
    { id: "corner", kind: "tower", at: [0, 1000] },
  ]);
  const rings = Object.fromEntries(blocks.map((b) => [b.id, b.ring]));
  const spans = Object.fromEntries(
    Object.entries(rings).map(([id, ring]) => {
      const y = ring.map((p) => p[1]);
      return [id, [Math.min(...y), Math.max(...y), area(ring)]];
    }),
  );
  expect(spans).toEqual({
    "wall-0": [0, 32.5, 65],
    "wall-1": [47.5, 100, 105],
    "gate-a": [30.5, 34.5, 18],
    "gate-b": [45.5, 49.5, 18],
    corner: [97.5, 102.5, 25],
  });
  expect(new Set(blocks.map((b) => b.height))).toEqual(new Set([6, 9]));
});

test("waterworks above ground are blocks, in the street where a building is in the way", () => {
  const layers = {
    "street-nodes": [
      { id: "west", at: [0, 0] as Point },
      { id: "east", at: [400, 0] as Point },
    ],
    "street-segments": [{ id: "way", from: "west", to: "east", width: 60 }],
    structures: [
      {
        id: "house",
        kind: "house",
        parcel: "lot",
        height: 550,
        footprint: box(100, 30, 200, 130),
      },
    ],
  };
  const items: Water[] = [
    { id: "pipe", kind: "private-pipe", at: [150, 60] },
    { id: "well", kind: "well", works: ["well"], at: [300, 100] },
    { id: "fountain", kind: "fountain", works: ["fountain"], at: [150, 30] },
    {
      id: "aqueduct",
      kind: "aqueduct",
      works: ["aqueduct"],
      width: 6,
      line: [
        [300, 200],
        [300, 500],
      ],
    },
  ];
  const blocks = waterBlocks(items, layers);
  expect(blocks.map((b) => b.id)).toEqual(["well", "fountain", "aqueduct"]);
  const corners = (i: number) =>
    at(blocks, i)
      .ring.map(([x, y]) => [Math.round(x * 100), Math.round(y * 100)])
      .sort(([a = 0, b = 0], [c = 0, d = 0]) => a - c || b - d);
  expect([corners(0).at(0), corners(0).at(-1)]).toEqual([
    [2930, 930],
    [3070, 1070],
  ]);
  // It is 3 m long and 1.8 m deep, 10 cm in front of the house.
  expect([corners(1).at(0), corners(1).at(-1)]).toEqual([
    [1350, 110],
    [1650, 290],
  ]);
  expect(at(blocks, 2)).toMatchObject({ kind: "aqueduct", height: 5 });
  const strange = [{ id: "mill", kind: "mill", works: ["mill"], at: [0, 0] }];
  expect(() => waterBlocks(strange as Water[], layers)).toThrow(
    "Missing size of mill mill",
  );
});

test("the Roman town draws every structure, as plain blocks where it allows them", async () => {
  const fixture = await imperialRome();
  const town = project(fixture);
  expect(town.ruleset).toBe("imperial-rome");
  const ids = new Set(town.sites.map((s) => s.id));
  expect(ids.size).toBe(town.sites.length);
  // The forum's open ground isn't a building.
  for (const { id } of (await readCity("imperial-rome")).structures)
    expect(ids.has(id), id).toBe(id !== "forum-ground");
  for (const { id } of fixture.blocks ?? []) expect(ids.has(id), id).toBe(true);
  // The two ranges of the market hall are 6 m deep, with a court between them.
  const ranges = town.sites.filter((s) => s.kind === "market-hall");
  const spans = ranges.map((s) => bounds(s.ring)).map(({ y0, y1 }) => [y0, y1]);
  expect(spans).toEqual([
    [95.5, 101.5],
    [81.6, 87.6],
  ]);
  expect(ranges.map((s) => s.entrances?.length)).toEqual([1, 0]);

  // Without any designs, only the kinds that have to have one are failures.
  const surface = {} as Finish;
  const pkg = {
    limits: { near: 1500, middle: 200, materials: 5 },
    buildings: {},
    materials: {
      surfaces: {
        street: surface,
        earth: surface,
        ground: surface,
        plaster: surface,
      },
      roof: {},
      wall: {},
    },
    fallback: { wall: "plaster", roof: "tile", ground: "earth" },
    parts: {},
    works: {},
    landmarks: { models: {} },
  } as unknown as Package;
  const { buffers, failures } = drawTown(pkg, town, "middle");
  const kinds = new Map(town.sites.map((s) => [s.id, s.kind]));
  expect(
    [...new Set(failures.map((id) => kinds.get(id) ?? id))].sort(),
  ).toEqual([
    "domus",
    "house",
    "insula",
    "lodging-house",
    "market-hall",
    "palaestra",
    "portico",
  ]);
  expect(buffers.get("street")?.index.length).toBeGreaterThan(0);
  expect(buffers.has("paving")).toBe(false);
});

test("a tileset for another ruleset is refused", async () => {
  const folder = join(import.meta.dir, "../../docs/examples/tileset");
  const { ruleset } = await imperialRome();
  if (!ruleset) throw Error("Expected a ruleset");
  await expect(readTileset(folder, ruleset)).rejects.toThrow(
    "Expected a tileset for imperial-rome, but this one is for high-medieval-france",
  );
  const { pkg, landmarks } = await readTileset(folder, france);
  expect(pkg.id).toBe(france.id);
  expect(landmarks).toBe(join(folder, "landmarks.json"));
});
