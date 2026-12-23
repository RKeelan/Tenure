import { weavers } from "./towns/weavers";
import { frenchTown } from "./towns/french";
import { join, resolve } from "node:path";
import Ajv from "ajv/dist/2020";
import schema from "../../schema/tileset-v1.json";
import society from "../../rulesets/high-medieval-france/society.json";
import {
  checkBands,
  checkFinishes,
  generateBuilding,
  unknownFinishes,
} from "./buildings";
import { project, type Fixture } from "./project";
import { locateWorks, type Package } from "./town";

const root = resolve(import.meta.dir, "..");
async function exportFixture(landmarks: string): Promise<Fixture> {
  const cmd = Bun.spawn(
    [
      "cargo",
      "run",
      "--quiet",
      "-p",
      "tenure-gen",
      "--features",
      "test-support",
      "--example",
      "french-town",
      "--",
      landmarks,
    ],
    {
      cwd: root,
      stdout: "pipe",
      stderr: "inherit",
      env: {
        ...process.env,
        CARGO_BUILD_JOBS: process.env.CARGO_BUILD_JOBS ?? "4",
      },
    },
  );
  const json = await new Response(cmd.stdout).text();
  if ((await cmd.exited) !== 0) throw Error("Town export failed");
  return frenchTown(JSON.parse(json));
}

export async function prepare(folder: string, fixture?: Fixture) {
  const output = join(root, "dist");
  const worker = await Bun.build({
    entrypoints: [join(root, "src/town-worker.ts")],
    outdir: output,
    target: "browser",
  });
  if (!worker.success)
    throw new AggregateError(worker.logs, "Worker build failed");
  const read = (name: string) => Bun.file(join(folder, name)).json();
  const ajv = new Ajv().addSchema(schema, "tileset");
  const manifest = await read("tileset.json");
  if (!ajv.validate(schema, manifest)) throw Error(ajv.errorsText());
  const data = { ...manifest };
  for (const name of [
    "Buildings",
    "Materials",
    "Parts",
    "Works",
    "Landmarks",
    "Far",
    "Library",
  ]) {
    const key = name.toLowerCase();
    if (key === "library" && !manifest.library) continue;
    data[key] = await read(manifest[key]);
    const validate = ajv.compile({ $ref: `tileset#/$defs/${name}` });
    if (!validate(data[key]))
      throw Error(`${key}: ${ajv.errorsText(validate.errors)}`);
  }
  const pkg: Package = data;
  if (pkg.id !== "high-medieval-france")
    throw Error("Expected the French tileset");
  const town = project(
    fixture ?? (await exportFixture(join(folder, manifest.landmarks))),
    pkg.parts,
    (owner, message) => console.warn(`${owner}: ${message}`),
  );
  const bands = society.wealth_bands.map((band) => band.id);
  const faults = [...checkFinishes(pkg), ...checkBands(pkg, bands)];
  if (faults.length) throw Error(faults.join("\n"));
  for (const name of unknownFinishes(pkg, town.finishes))
    console.warn(`Unknown finish "${name}" in the town's factors`);
  const assets = new Set<string>();
  for (const surface of Object.values(pkg.materials.surfaces)) {
    for (const map of [surface.baseColour, surface.normal, surface.orm])
      if (map) assets.add(map.path);
  }
  for (const detail of ["near", "middle"] as const) {
    const { placements, failures } = locateWorks(pkg, town, detail);
    if (failures.length) throw Error(`Missing landmarks ${failures}`);
    for (const { mesh } of placements) assets.add(mesh.path);
  }
  const { reserved } = locateWorks(pkg, town, "near");
  const rejected = new Map<string, string>();
  const kinds = new Set<string>();
  for (const site of town.sites) {
    if (reserved.has(site.id)) continue;
    kinds.add(site.kind);
    const b = generateBuilding(pkg, site, town.finishes);
    if (b.plan && "courtDoorOmitted" in b.plan)
      console.warn(`${site.id}: No room for a door at the end of its path`);
    if (b.mode !== "planned" || !b.near || !b.middle) {
      if (!rejected.has(site.kind))
        rejected.set(
          site.kind,
          site.id +
            " " +
            [...new Set(b.diagnostics.map((d) => d.reason))].join(", "),
        );
    }
  }
  if (rejected.size)
    throw Error(
      `Unplanned buildings: ${JSON.stringify(Object.fromEntries(rejected))}`,
    );
  for (const part of Object.values(pkg.parts)) {
    for (const mesh of [part.near, part.middle])
      if ("path" in mesh) assets.add(mesh.path);
  }
  for (const path of assets) {
    if (!/^[\w-]+\.(glb|ktx2)$/.test(path))
      throw Error(`Unexpected file ${path}`);
    await Bun.write(join(output, "town", path), Bun.file(join(folder, path)));
  }
  for (const file of ["basis_transcoder.js", "basis_transcoder.wasm"]) {
    await Bun.write(
      join(output, "town", file),
      Bun.file(join(root, "node_modules/three/examples/jsm/libs/basis", file)),
    );
  }
  await Bun.write(join(output, "town/package.json"), JSON.stringify(pkg));
  await Bun.write(join(output, "town/city.json"), JSON.stringify(town));
  console.log(
    town.sites.length - reserved.size,
    "ordinary structures,",
    kinds.size,
    "building types,",
    town.reservations.length,
    "landmarks,",
    assets.size,
    "assets",
  );
}

if (import.meta.main) {
  const folder = Bun.argv[2];
  if (!folder)
    throw Error("Usage: bun src/prepare.ts <tileset directory> [weavers]");
  const example = Bun.argv[3];
  if (example && example !== "weavers") throw Error("Unknown example");
  await prepare(resolve(folder), example ? weavers : undefined);
}
