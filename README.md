# Tenure

[![CI](https://github.com/RKeelan/Tenure/actions/workflows/ci.yml/badge.svg)](https://github.com/RKeelan/Tenure/actions/workflows/ci.yml)

Tenure is a city builder and simulator for pre-modern settlements.

## Layout

* `crates/tenure-core` holds the data model: the city document, rulesets, geometry, identifiers, queries and validation.
* `crates/tenure-sim` is the simulation, which advances a city a day at a time.
* `crates/tenure-gen` generates filler for the parts of a city nobody authored.
* `crates/tenure-draw` draws the flat maps as SVG.
* `crates/tenure-server` holds a city in memory, runs the simulation and serves the client.
* `crates/tenure` is the command-line program.
* `client/` is the web client, in TypeScript with Three.js, built with Bun.
* `cities/` holds the [reference towns](docs/specs/reference-towns.md#the-towns-checked-in), small cities that tests load and the simulation is calibrated against.

## French reference town

The [market town fixture](crates/tenure-gen/examples/french-town.rs) uses the [reference town builder](docs/specs/reference-towns.md) and the High Medieval France ruleset. It needs a local [format 1 tileset](docs/specs/tileset.md) with the French building and work catalogues, parish church, priory and outdoor parts used by the [parcel layouts](client/src/land.ts) and [river survey](client/src/terrain.ts). The artwork is supplied separately.

From `client/`, with Rust, Bun and a local HTTP server installed, run the following commands. Replace `<tileset>` with the directory containing `tileset.json`.

```sh
bun install --frozen-lockfile
bun run build
bun src/prepare.ts <tileset>
python -m http.server 8000 --bind 127.0.0.1 --directory dist
```

Open [the town](http://127.0.0.1:8000/). Choose a location, drag to orbit, right-drag to pan and scroll to zoom. Auto selects detail for each building, landmark and outdoor object by its apparent height, switching near 40% of the viewport height. Near and Middle apply to the whole town for comparison. Choose an ordinary day, weekly market or annual fair to change the stalls without moving the camera.

Preparation validates the catalogues, builds and validates the city layers, and checks every ordinary building at both levels. It writes a static [presentation](docs/specs/presentation.md) snapshot to `dist/town/city.json` alongside the package data and assets. Rebuild and prepare again after changing the client, fixture or tileset. Keep the generated files local.

The fixture covers a rectangular street grid with flush rows of houses, a market, a river crossing, fortifications and two reserved sites. The [projection](client/src/project.ts) matches entrances to street edges, clips party walls and orients towers to their wall walks. The [client](client/src/render.ts) draws a static snapshot. The French preview supplies the yard layouts, paths, planting, market stalls, mill levels and river banks. When the fixture omits the establishments layer, the block at the Shopfront and Yard cameras includes five example businesses. These placements have no effect on the simulation.

## Building generator

The [building generator](client/src/buildings/index.ts) is available to TypeScript consumers as `tenure-client/buildings` from a local dependency on `client/`. It works in a worker or in Bun without a renderer.

```ts
import { generateBuilding, type Catalogue } from "tenure-client/buildings";

declare const catalogue: Catalogue;
const building = generateBuilding(catalogue, {
  id: "house-17", kind: "house", seed: 517742415,
  ring: [[0, 0], [10, 0], [10, 6], [4, 6], [4, 12], [0, 12]],
  floor: 0, height: 7.7, storeys: 2, wall: "stone", roof: "tile",
  streets: [{ edge: 0, start: 0, end: 10, segment: "road", side: "left", piece: 0, margins: [0, 5] }],
});
console.log(building.near?.triangles, building.middle?.triangles, building.diagnostics);
```

Pass the building, part and material catalogues from a validated [format 1 tileset](docs/specs/tileset.md), together with the manifest's defaults and limits. The [input types](client/src/buildings/types.ts) describe a single ordinary structure after the [site and entrance calculations](docs/specs/presentation.md). Supply coordinates and distances in metres. Each street interval refers to an original footprint edge. A matched door points to the index of that interval in `streets` and a distance from the original edge's start. Projection intervals give the permitted outward distance at each end and the absolute elevation at which it applies. Unspecified intervals allow no projection.

The result is structured-cloneable. A planned building has one plan and two drawings. Massing uses one drawing at both levels. An omitted building has no drawings. Diagnostics identify failed candidates, including counts at both levels on budget failure.

Each drawing groups indexed triangles by surface. Add `origin` to batch positions to recover east, north and elevation. Feature ranges index the batch's index array. For a mesh instance, apply `part.scale` in local space, then use `part.axis` for right, elevation for up and the right-hand normal of the axis in plan for out. The pivot `part.position` is absolute. The consumer supplies decoded meshes, restores `colourScale` once on vertex RGB and binds the named surfaces. Triangle totals include instances. The [generator tests](client/src/buildings/generator.test.ts) show complete inputs for the five example plans.

## Commands

From the repository root, for the Rust workspace:

- `cargo build`—build
- `cargo test --all-features`—run the tests
- `cargo llvm-cov --all-targets --all-features --fail-under-lines 75`—run the tests with coverage
- `cargo fmt --all`—format
- `cargo clippy --all-targets --all-features -- -D warnings`—lint
- `cargo deny check`—check dependencies for advisories, licences and wildcard versions

From `client/`, for the web client:

- `bun install`—install dependencies
- `bun ./index.html`—serve the client with Bun's dev server
- `bun run build`—bundle into `dist/`
- `bun test`—run the tests with coverage
- `bun run lint`, `bun run lint:pkg`—lint the code and `package.json`
- `bun fmt`—format; `bun fmt --check` checks without writing
- `bun check`—type check
