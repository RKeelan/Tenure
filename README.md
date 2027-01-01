# Tenure

[![CI](https://github.com/RKeelan/Tenure/actions/workflows/ci.yml/badge.svg)](https://github.com/RKeelan/Tenure/actions/workflows/ci.yml)

Tenure is a city builder and simulator for pre-modern settlements.

## Layout

* `crates/tenure-core` holds the data model: the city document and edits to it, rulesets, geometry, identifiers, queries and validation.
* `crates/tenure-sim` is the simulation, which advances a city a day at a time.
* `crates/tenure-gen` generates filler for the parts of a city nobody authored.
* `crates/tenure-draw` draws the flat maps as SVG.
* `crates/tenure-buildings` is the Rust port of the client's [building generator](#building-generator). It plans and draws a building from its site and a tileset's building, part and material catalogues.
* `crates/tenure-prepare` reads a city or builds a reference town and projects its survey into the sites, works and terrain that `tenure-town` draws. It aligns buildings with their lots, finds their street and court faces, lays out roads and yards, and places plants and outdoor objects. It is the Rust port of `city.ts`, `towns/`, `project.ts`, `align.ts`, `access.ts`, `infer.ts`, `outdoors.ts`, `lots.ts`, `routes.ts`, `fences.ts` and `land.ts` in `client/src/`.
* `crates/tenure-town` draws a prepared town from its `city.json` and `package.json`, with the buildings of `tenure-buildings`. It is the Rust port of `drawTown` in `client/src/geometry.ts`.
* `crates/tenure-town-wasm` is the WebAssembly module through which the client [draws a town with that crate](#drawing-in-webassembly).
* `crates/tenure-server` holds a city in memory, runs the simulation and serves the client.
* `crates/tenure` is the command-line program.
* `client/` is the web client, in TypeScript with Three.js, built with Bun.
* `cities/` holds the [reference towns](docs/specs/reference-towns.md#the-towns-checked-in), small cities that tests load and the simulation is calibrated against.

## French reference town

The [market town fixture](crates/tenure-gen/examples/french-town.rs) uses the [reference town builder](docs/specs/reference-towns.md) and the High Medieval France ruleset. It needs a local [format 1 tileset](docs/specs/tileset.md) with the French building and work catalogues, parish church, priory and outdoor parts used by the [parcel layouts](client/src/land.ts) and [river survey](client/src/towns/french.ts). The artwork is supplied separately.

From `client/`, with Rust, [wasm-pack](https://github.com/wasm-bindgen/wasm-pack), Bun and a local HTTP server installed, run the following commands. Replace `<tileset>` with the directory containing `tileset.json`.

```sh
bun install --frozen-lockfile
bun run build
bun src/prepare.ts <tileset>
python -m http.server 8000 --bind 127.0.0.1 --directory dist
```

Open [the town](http://127.0.0.1:8000/). Choose a location, drag to orbit, right-drag to pan and scroll to zoom. Auto selects detail for each building, landmark and outdoor object by its apparent height, switching near 40% of the viewport height. Near and Middle apply to the whole town for comparison. Choose an ordinary day, weekly market or annual fair to change the stalls without moving the camera.

Preparation validates the catalogues, builds and validates the city layers, and checks every ordinary building at both levels. It writes a static [presentation](docs/specs/presentation.md) snapshot to `dist/town/city.json` alongside the package data and assets. Rebuild and prepare again after changing the client, fixture or tileset. Keep the generated files local.

The fixture covers a rectangular street grid with flush rows of houses, a market, a river crossing, fortifications and two reserved sites. The [projection](client/src/project.ts) matches entrances to street edges, clips party walls and orients towers to their wall walks. The [client](client/src/render.ts) draws a static snapshot. The French preview supplies the yard layouts, paths, planting, market stalls, mill levels and river banks. When the fixture omits the establishments layer, the block at the Shopfront and Yard cameras includes five example businesses. These placements have no effect on the simulation.

### Preparing a town with Rust

The `tenure prepare` command runs the same preparation in Rust. After installing the client dependencies, run one of these commands from the repository root. Use a French tileset for the first two and an Imperial Rome tileset for the third.

```sh
cargo run -p tenure -- prepare <tileset>
cargo run -p tenure -- prepare <tileset> weavers
cargo run -p tenure -- prepare <tileset> rome
```

The output goes to `client/dist/town`. Use `--output <directory>` to write the files elsewhere. The command replaces the files it supplies and leaves other files in place. It copies the Basis texture decoder from `client/node_modules/three/examples/jsm/libs/basis` and reads the Roman town from `cities/imperial-rome`. Use `--basis <directory>` and `--rome <directory>` to supply these inputs from elsewhere. The command prints the counts and warnings as JSON. Add `--format text` to read them as text.

To compare the two commands, prepare the same town with the same tileset in two empty directories. Set `TENURE_BUN_TOWN` and `TENURE_RUST_TOWN` to their absolute paths and run `cargo test -p tenure --test prepared`. The test compares the catalogues, the town and every asset. It allows a difference of 10⁻⁹ m in coordinates because Bun and Rust can round trigonometric functions differently.

### Drawing in WebAssembly

The client draws a town in a worker, with the Rust crate `tenure-town` as a WebAssembly module. `bun run build` makes the page, the worker and the module. When only the TypeScript has changed, `bun run build:page` is quicker: it uses the module of the last build.

The worker and the module go in a folder of `dist/` named after a hash of their contents, and the page's script holds the folder's name, so a browser never uses a new page with an old module from its cache. A build removes the folders of earlier ones once its page is finished.

The build gives the module neutral names for the folders that it was built from, because Rust's error messages contain the paths of source files. It fails if the module still holds the path of a home folder, of the repository or of Cargo's registry.

The crate is a port of `drawTown` in `client/src/geometry.ts`, and its tests [compare the two](#building-generator). The Bun preparation script uses the TypeScript building generator and `locateWorks`. The Rust command uses `tenure-buildings` and `tenure-town`.

### Other town layouts

Run `bun src/prepare.ts <tileset> weavers` to replace the preview with [Weavers' End](client/src/towns/weavers.ts). Reload the same viewer. Two cottages share a court and a well, with a gated side passage to the street. Choose Side passage to see the routes to the gate, or Well court for the approach to the well. Run preparation without the final argument to restore the market town.

The [fixture](client/src/project.ts) can supply named views, market options, terrain strips and outdoor works. The first view and market option are selected initially. Each option lists the groups of works visible in addition to permanent works. Without presets, preparation frames the parcels, streets, fortifications and wells. A site without a terrain survey gets level ground, with an opening for each river and pond. A pond in a parcel stays free of paving and planting. Where rivers meet, the higher water stops at the bank of the lower. Other water, such as a pond, is drawn flat over its outline, with vertical sides up to the ground. A structure's `courtLevel` is the lowest height at which parts can project on the court side, in metres relative to its floor. Negative values are below the floor. The default is -0.3 for a mill and zero for other buildings.

Parcel rings, fences and route points use decimetres. Each surveyed route begins at a structure's court door and follows the surveyed bends to a gate or well apron. Routes from the same building share a door. Supply routes for side passages and complex courts.

Preparation treats surveyed and [inferred](client/src/infer.ts) routes differently:

- A surveyed route is part of the town's data. Preparation stops with an error naming the lot if its door, gate or well doesn't fit, if its path leaves the parcel or crosses a building or well step, if its gate has no fence, or if a surveyed fence stands too close beside it. A path between two fences needs 1.38 m.
- A house without a surveyed route gets an inferred one: to a well behind its door, along a shared lane, or straight out through a gate in the rear fence. If the first choice doesn't fit, preparation moves the door, or stops the path short of the obstacle. If nothing fits, it leaves the route out. An inferred route never stops a town from being prepared.

Preparation [lays out the lots](client/src/land.ts) in six steps:

1. Classify each lot. It is shared if it has more than one dwelling, its `use` is `court`, or it backs onto a well up to 3.5 m inside its rear boundary or 1.75 m behind it. Otherwise it is private.
2. Give the rectangular yards around a shared well a lane on one line, chosen to connect as many of them as possible.
3. Lay the surveyed routes, then the inferred ones.
4. Lay the surveyed fences. A parcel without any gets inferred ones: only along the sides of a court or a yard around a shared well, and around any other yard. A fence opens where a path crosses it, and an inferred one also opens for the gate of a neighbouring lot.
5. Place gates where the routes pass through fences.
6. Place planting and outdoor objects clear of the paths, fences and each other, and turn the bench at each well to a free side.

Paths are 1.14 m wide, and stay clear along with the approach to each street door and the last step to a well. Preparation prints a message for each surveyed object it leaves out because it blocks a path, for each stretch of fence it leaves out beside one, for each surveyed object that overlaps a fence, for each lot that has no path to its shared well, and for each building with no room for a court door at the end of its path. The snapshot records paths and gate positions in metres.

## Roman reference town

Run `bun src/prepare.ts <tileset> rome` with an Imperial Rome tileset to prepare the [small Roman town](cities/imperial-rome) from its [checked-in layers](docs/specs/reference-towns.md#the-towns-checked-in). Build, serve and open it in the same way as the [French town](#french-reference-town). Preparing it doesn't need Rust, but building the client does. Preparation stops with an error if the tileset is for another ruleset.

The [fixture](client/src/towns/rome.ts) shows the streets, buildings, walls and waterworks. The lots are bare earth, without paths, fences or planting. The kinds of building in its `plain` list are drawn as plain blocks where no design in the tileset fits them, and preparation prints how many there are of each and why. Any other building without a design is an error. Walls, towers, gates and waterworks are always [plain blocks](client/src/city.ts). The town's layers don't give their heights, so the client uses the same height for each of a kind. A fountain or water tower recorded against a building is drawn in the street beside it. The market hall and palaestra are each drawn as two ranges with a court between them.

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

The Rust crate `tenure-buildings` has to give the same results as the TypeScript does in [Node](https://nodejs.org/), to the last bit, and `cargo doc -p tenure-buildings --open` shows how to call it. Its tests compare it with recordings of what the TypeScript returns, both natively and in WebAssembly. Run `bun run record` after changing `client/src/buildings/`, and commit the recordings that it writes to `crates/tenure-buildings/tests/recordings/`. It needs Node 22, because other versions, browsers and Bun can differ in the last bits. To record and compare other tilesets, name a folder for the recordings and the folders of the tilesets, as in `bun run record <folder> <tileset>`, then run the tests with `TENURE_RECORDINGS` set to the first. A folder of a prepared town, `dist/town`, records the buildings of its sites.

The Rust crate `tenure-town` has to give the same results as `drawTown` in the same way. Run `bun run record:town` after changing `drawTown`. To compare prepared towns, name a folder for the recordings and the towns' folders, as in `bun run record:town <folder> dist/town`, then run the tests with `TENURE_TOWNS` set to the first.

The Rust crate `tenure-prepare` is compared in the same way. Run `bun run record:prepare` after changing one of the files that it ports. To compare how other towns are aligned and laid out, name a folder for the recordings and JSON files that each hold a `Fixture`, as in `bun run record:prepare <folder> <fixture>`, then run the tests with `TENURE_PREPARED` set to the first.

## Commands

From the repository root, for the Rust workspace:

- `cargo build`—build
- `cargo test --all-features`—run the tests
- `cargo llvm-cov --all-targets --all-features --fail-under-lines 75`—run the tests with coverage
- `wasm-pack test --node crates/tenure-buildings --lib`—run the building generator's comparisons in WebAssembly, with [wasm-pack](https://github.com/wasm-bindgen/wasm-pack)
- `wasm-pack test --node crates/tenure-town --lib`—run the town's comparisons in WebAssembly
- `wasm-pack test --node crates/tenure-prepare --lib`—run the comparisons of a town's preparation in WebAssembly
- `wasm-pack test --node crates/tenure-town-wasm --lib`—run the tests of the client's module
- `cargo fmt --all`—format
- `cargo clippy --all-targets --all-features -- -D warnings`—lint
- `cargo deny check`—check dependencies for advisories, licences and wildcard versions

From `client/`, for the web client:

- `bun install`—install dependencies
- `bun ./index.html`—serve the page without a town with Bun's dev server; a town needs the page in `dist/`
- `bun run build`—build the page and the WebAssembly module into `dist/`; add `--dev` to build a module that takes less time to build and more to run
- `bun run build:page`—build the page into `dist/` with the last module
- `bun run record`—record the building generator's results for the Rust port's tests
- `bun test`—run the tests with coverage; the comparison of the WebAssembly module with the recordings is skipped until it is built
- `bun run lint`, `bun run lint:pkg`—lint the code and `package.json`
- `bun fmt`—format; `bun fmt --check` checks without writing
- `bun check`—type check
