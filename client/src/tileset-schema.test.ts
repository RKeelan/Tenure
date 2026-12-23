import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import fourStoreys from "../../docs/examples/tileset/four-storeys.json";
import france from "../../docs/examples/tileset/france.json";
import frenchPalette from "../../docs/examples/tileset/france-far.json";
import landmarks from "../../docs/examples/tileset/landmarks.json";
import materials from "../../docs/examples/tileset/materials.json";
import parts from "../../docs/examples/tileset/parts.json";
import rome from "../../docs/examples/tileset/rome.json";
import romanPalette from "../../docs/examples/tileset/rome-far.json";
import library from "../../docs/examples/tileset/library.json";
import manifest from "../../docs/examples/tileset/tileset.json";
import works from "../../docs/examples/tileset/works.json";
import french from "../../rulesets/high-medieval-france/settlements.json";
import roman from "../../rulesets/imperial-rome/settlements.json";
import frenchSociety from "../../rulesets/high-medieval-france/society.json";
import romanSociety from "../../rulesets/imperial-rome/society.json";
import schema from "../../schema/tileset-v1.json";
import { checkBands } from "./buildings";
import type { Catalogue } from "./buildings/types";

const ajv = new Ajv2020().addSchema(schema, "tileset");

function catalogue(name: keyof typeof schema.$defs) {
  return ajv.compile({ $ref: `tileset#/$defs/${name}` });
}

test("the manifest selects format 1 and package-relative paths", () => {
  const validate = ajv.compile(schema);
  expect(validate(manifest)).toBe(true);
  expect(validate({ ...manifest, format: 2 })).toBe(false);
  for (const far of [
    "../far.json",
    "a/../b",
    "/far",
    "a\\b",
    "a:%2ffar",
    "https://example.org/far",
  ]) {
    expect(validate({ ...manifest, far })).toBe(false);
  }
});

test("the building catalogues describe all five example plans", () => {
  const validate = catalogue("Buildings");
  for (const rules of [france, rome, fourStoreys]) {
    expect(validate(rules), ajv.errorsText(validate.errors)).toBe(true);
  }
  expect(Object.keys(france).sort()).toEqual(["house", "market-hall"]);
  expect(Object.keys(rome).sort()).toEqual(["house", "insula"]);
  expect(fourStoreys.house[0]?.grades).toHaveLength(2);
  for (const [catalogue, rules] of [
    [france, french],
    [rome, roman],
  ] as const) {
    for (const [kind, entries] of Object.entries(catalogue)) {
      const form = rules.works.find((work) => work.id === kind)?.form;
      if (form?.kind !== "building" || !form.roof || !form.wall)
        throw new Error(`Unknown building ${kind}`);
      for (const { when, roof } of entries) {
        for (const wall of when.wall) expect(form.wall.allowed).toContain(wall);
        const coverings = "roof" in when ? when.roof : form.roof.allowed;
        expect(coverings).toEqual([roof.surface]);
        expect(form.roof.allowed).toContain(roof.surface);
      }
    }
  }
});

test("the example rules weigh only bands that their ruleset declares", () => {
  for (const [rules, society] of [
    [france, frenchSociety],
    [fourStoreys, frenchSociety],
    [rome, romanSociety],
  ] as const) {
    const buildings = rules as unknown as Catalogue["buildings"];
    const bands = society.wealth_bands.map((band) => band.id);
    expect(checkBands({ buildings }, bands)).toEqual([]);
  }
});

test("a library names lists of one or more rows", () => {
  const validate = catalogue("Library");
  const list = library.rows["upper-windows"];
  expect(validate({})).toBe(true);
  expect(validate(library), ajv.errorsText(validate.errors)).toBe(true);
  for (const rows of [
    { "upper-windows": [] },
    { "upper-windows": list, all: ["upper-windows"] },
    { "Upper windows": list },
  ])
    expect(validate({ rows })).toBe(false);
  const rules = catalogue("Buildings");
  for (const [rows, valid] of [
    [["upper-windows", ...list], true],
    [["Upper windows"], false],
    ["upper-windows", false],
  ] as const)
    expect(rules({ house: [{ ...france.house[0], rows }] })).toBe(valid);
  for (const [finishes, valid] of [
    [[{ finish: "white", weight: 2, wall: ["timber"], roof: ["tile"] }], true],
    [[{ finish: "white", weights: { rich: 65535 } }], true],
    [[{ finish: "white", weights: { rich: 65536 } }], false],
    [[{ finish: "white", weight: 0 }], false],
    [[{ weight: 1 }], false],
    [[], false],
  ] as const)
    expect(rules({ house: [{ ...france.house[0], finishes }] })).toBe(valid);
  expect(validate({ finishes: { white: { rows: {} } } })).toBe(false);
  const { library: _, ...rest } = manifest;
  expect(ajv.compile(schema)(rest)).toBe(true);
});

test("a tall rear atrium has one independent storey", () => {
  const validate = catalogue("Buildings");
  const atrium = {
    rearHeight: 5,
    rearRoof: {
      family: "inward",
      pitch: 30,
      opening: [0.5, 0.5],
      surface: "tile",
    },
  };
  for (const rearStoreys of [1, 2]) {
    const ranges = { ...atrium, rearStoreys };
    expect(validate({ house: [{ ...rome.house[0], ranges }] })).toBe(
      rearStoreys === 1,
    );
  }
});

test("roof edges need an overhang, and soffits a thickness", () => {
  const validate = catalogue("Roof");
  const flat = { family: "flat", surface: "tile" };
  const gable = { family: "gable", pitch: 45, surface: "tile" };
  const edge = { surface: "oak" };
  const eaves = { thickness: 0.1, overhang: 0.2 };
  for (const [roof, valid] of [
    [{ ...gable, ...eaves, edge }, true],
    [{ ...gable, ...eaves, edge: { ...edge, at: "gable", drop: 0.1 } }, true],
    [{ ...gable, thickness: 0.1, soffit: "oak" }, true],
    [{ ...flat, ...eaves, edge: { ...edge, at: "eave" } }, true],
    [{ ...flat, ...eaves, edge: { ...edge, at: "gable" } }, false],
    [{ ...gable, ...eaves, edge: { at: "gable" } }, false],
    [{ ...gable, ...eaves, edge: { ...edge, at: "ridge" } }, false],
    [{ ...gable, ...eaves, edge: { ...edge, drop: -0.1 } }, false],
    [{ ...gable, ...eaves, thickness: 0, edge }, false],
    [{ ...gable, thickness: 0.1, edge }, false],
    [{ ...gable, soffit: "oak" }, false],
  ] as const)
    expect(validate(roof), JSON.stringify(roof)).toBe(valid);
});

test("a frame row must fit within the atlas", () => {
  const validate = catalogue("Storey");
  const frame = france.house[0]?.storeys[1];
  for (const base of [0, 2 / 3, 0.67, 1]) {
    const pattern = { ...frame?.pattern, base };
    expect(validate({ ...frame, pattern })).toBe(base <= 2 / 3);
  }
});

test("layout operations and reductions have closed vocabularies", () => {
  const validate = catalogue("Buildings");
  const hall = france["market-hall"][0];
  for (const change of [
    { layout: "script" },
    { layout: "single" },
    { layout: "ranges", bays: undefined },
    { bays: undefined },
    { pitch: 50 },
    { roof: { family: "gable", pitch: 45, surface: "tile", hipChance: 1 } },
    { reductions: ["omit-windows"] },
    { roof: { family: "inward", surface: "tile", pitch: 30 } },
    { placements: [{ at: "roof", part: "hoist", callback: "run" }] },
  ]) {
    expect(validate({ "market-hall": [{ ...hall, ...change }] })).toBe(false);
  }
});

test("parts can pair a mesh with an atlas region, and reveals need both attributes", () => {
  const validate = catalogue("Parts");
  expect(validate(parts)).toBe(true);
  const { near } = parts.window;
  for (const change of [
    { attributes: ["opening"] },
    { attributes: ["lining"] },
    { colourScale: 0.5 },
  ]) {
    expect(
      validate({ window: { ...parts.window, near: { ...near, ...change } } }),
    ).toBe(false);
  }
  expect(catalogue("Materials")(materials)).toBe(true);
});

test("surface decorations use ground or centreline anchors", () => {
  expect(catalogue("Works")(works)).toBe(true);
  const validate = catalogue("Work");
  for (const at of ["roof", "ground", "centreline"]) {
    const placements = [{ at, part: "stone", spacing: 1.5 }];
    expect(validate({ ...works.paving.draw, placements })).toBe(
      at === "centreline",
    );
  }
  expect(
    validate({
      ...works.paving.draw,
      placements: [{ at: "ground", part: "stone" }],
    }),
  ).toBe(true);
  expect(catalogue("Works")({ quay: { draw: { operation: "infer" } } })).toBe(
    false,
  );
});

test("a named building identifies its member independently of kind", () => {
  const validate = catalogue("Landmarks");
  const named = landmarks.features.town["east-house"];
  const model = landmarks.models["two-ranges"];
  expect(named.member).not.toBe(model.principal);
  expect(Object.hasOwn(model.placement.members, named.member)).toBe(true);
  for (const entry of [{ model: named.model }, { hospital: named.model }]) {
    expect(
      validate({ ...landmarks, features: { town: { house: entry } } }),
    ).toBe(false);
  }
  expect(
    validate({ ...landmarks, crossings: { town: { road: "stone-bridge" } } }),
  ).toBe(false);
});

test("a compound needs members and a bridge needs two anchors", () => {
  const validate = catalogue("Landmarks");
  expect(validate(landmarks), ajv.errorsText(validate.errors)).toBe(true);
  const compound = landmarks.models["two-ranges"];
  const bridge = landmarks.models["stone-bridge"];
  const crossing = { ...bridge.placement.crossing, anchors: [[0, 2, 0]] };
  for (const model of [
    { ...compound, placement: { ...compound.placement, members: {} } },
    { ...bridge, placement: { ...bridge.placement, crossing } },
    { ...bridge, placement: { ...bridge.placement, crossing: undefined } },
  ]) {
    expect(validate({ models: { example: model } })).toBe(false);
  }
});

for (const [name, rules, palette] of [
  ["France", french, frenchPalette],
  ["Rome", roman, romanPalette],
] as const) {
  test(`${name} palette covers each building once with its defaults and all overrides`, () => {
    expect(catalogue("Far")(palette)).toBe(true);
    const defaults = new Map<string, { roof: string; wall: string }>();
    for (const { kinds, roof, wall } of palette.groups) {
      for (const kind of kinds) {
        expect(defaults.has(kind)).toBe(false);
        defaults.set(kind, { roof, wall });
      }
    }
    const roofs = new Set<string>();
    const walls = new Set<string>();
    for (const { id, form } of rules.works) {
      if (form.kind !== "building") continue;
      const { roof, wall } = form;
      if (!roof || !wall)
        throw new Error(`Missing construction data for ${id}`);
      expect(defaults.get(id)).toEqual({
        roof: roof.default,
        wall: wall.default,
      });
      defaults.delete(id);
      for (const material of roof.allowed) roofs.add(material);
      for (const material of wall.allowed) walls.add(material);
    }
    expect(defaults.size).toBe(0);
    expect(new Set(Object.keys(palette.roof))).toEqual(roofs);
    expect(new Set(Object.keys(palette.wall))).toEqual(walls);
  });
}
