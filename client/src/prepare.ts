import { weavers } from "./towns/weavers";
import { frenchTown } from "./towns/french";
import { imperialRome } from "./towns/rome";
import { join, resolve } from "node:path";
import {
  checkBands,
  checkFinishes,
  generateBuilding,
  unknownFinishes,
} from "./buildings";
import { france, project, type Fixture } from "./project";
import { readTileset } from "./tileset";
import { locateWorks } from "./town";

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
    entrypoints: ["town-worker", "wasm-worker"].map((name) =>
      join(root, `src/${name}.ts`),
    ),
    outdir: output,
    target: "browser",
  });
  if (!worker.success)
    throw new AggregateError(worker.logs, "Worker build failed");
  const ruleset = fixture?.ruleset ?? france;
  const { pkg, landmarks } = await readTileset(folder, ruleset);
  const town = project(
    fixture ?? (await exportFixture(landmarks)),
    pkg.parts,
    (owner, message) => console.warn(`${owner}: ${message}`),
  );
  const bands = ruleset.society.wealth_bands.map((band) => band.id);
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
  const plain = new Map<string, number>();
  const kinds = new Set<string>();
  for (const site of town.sites) {
    if (reserved.has(site.id)) continue;
    kinds.add(site.kind);
    const b = generateBuilding(pkg, site, town.finishes);
    if (b.plan && "courtDoorOmitted" in b.plan)
      console.warn(`${site.id}: No room for a door at the end of its path`);
    if (b.mode === "planned" && b.near && b.middle) continue;
    const reasons = [...new Set(b.diagnostics.map((d) => d.reason))].join(", ");
    if (b.mode === "massing" && town.plain?.includes(site.kind)) {
      const key = `${site.kind}: ${reasons}`;
      plain.set(key, (plain.get(key) ?? 0) + 1);
    } else if (!rejected.has(site.kind))
      rejected.set(site.kind, `${site.id} ${reasons}`);
  }
  for (const [key, count] of plain)
    console.warn(`${count} plain ${count > 1 ? "blocks" : "block"} for ${key}`);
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
  const [folder, example] = Bun.argv.slice(2);
  if (!folder)
    throw Error("Usage: bun src/prepare.ts <tileset directory> [weavers|rome]");
  if (example && example !== "weavers" && example !== "rome")
    throw Error("Unknown example");
  const fixture = example === "rome" ? await imperialRome() : weavers;
  await prepare(resolve(folder), example ? fixture : undefined);
}
