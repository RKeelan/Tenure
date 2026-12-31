/**
 * Builds the client into `dist/`: the page, the worker that draws a town, and
 * the WebAssembly module that the worker uses.
 */
import { createHash } from "node:crypto";
import { readdir, rm } from "node:fs/promises";
import { homedir } from "node:os";
import { join, resolve } from "node:path";
import { cache, privatePath } from "./build-paths";

const client = resolve(import.meta.dir, "..");
const root = resolve(client, "..");
/** The loader that wasm-pack makes for the module */
const loader = join(cache, "tenure_town_wasm.js");
const binary = "tenure_town_wasm_bg.wasm";

/** The folders whose names the module would hold, and what to put for them */
async function replaced() {
  const cargo = process.env.CARGO_HOME ?? join(homedir(), ".cargo");
  const sysroot = await Bun.$`rustc --print sysroot`.cwd(root).text();
  return [
    [root, "/tenure"],
    [cargo, "/cargo"],
    [join(cargo, "registry", "src"), "/crates"],
    [sysroot.trim(), "/rust"],
  ] as const;
}
async function buildModule(dev: boolean) {
  if (!Bun.which("wasm-pack"))
    throw Error(
      "Building the client needs wasm-pack: run `cargo install wasm-pack`, or `bun run build:page` if only the page has changed",
    );
  // This form of the setting allows spaces in the paths.
  const flags = [
    ...(process.env.CARGO_ENCODED_RUSTFLAGS?.split("\x1f") ??
      process.env.RUSTFLAGS?.split(" ") ??
      []),
    ...(await replaced()).map(
      ([from, to]) => `--remap-path-prefix=${from}=${to}`,
    ),
  ].filter(Boolean);
  const pack = Bun.spawn(
    [
      "wasm-pack",
      "build",
      join(root, "crates/tenure-town-wasm"),
      "--target",
      "web",
      "--no-pack",
      "--no-typescript",
      "--out-dir",
      cache,
      ...(dev ? ["--dev"] : []),
    ],
    {
      stdout: "inherit",
      stderr: "inherit",
      env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: flags.join("\x1f") },
    },
  );
  if ((await pack.exited) !== 0) throw Error("WebAssembly build failed");
}

/** Which module to use: a new one, a new one that is quick to build and slow, or the last */
export type Module = "release" | "dev" | "last";
/**
 * Build the worker and its module into a folder of `output`, then a page that
 * uses them. The folder is named after what is in it, so that a browser never
 * uses one build's page with another's worker. `page` is given the worker's
 * address from `output`, and builds the page. The folders of earlier builds go
 * only after that, so that a build that fails leaves the last page working.
 */
export async function buildClient(
  output: string,
  module: Module,
  page: (worker: string) => Promise<unknown>,
) {
  if (module !== "last") await buildModule(module === "dev");
  else if (!(await Bun.file(loader).exists()))
    throw Error(
      "The WebAssembly module hasn't been built: run `bun run build`",
    );
  const { outputs } = await Bun.build({
    entrypoints: [join(client, "src/wasm-worker.ts")],
    target: "browser",
    // Without this, comments give the modules' paths from the current folder.
    minify: { whitespace: true },
    plugins: [
      {
        name: "module",
        setup(build) {
          build.onResolve({ filter: /^tenure-town-wasm$/ }, () => ({
            path: loader,
          }));
        },
      },
    ],
  });
  const [worker] = outputs;
  if (!worker || outputs.length !== 1) throw Error("Unexpected worker files");
  const files = {
    "worker.js": new Uint8Array(await worker.arrayBuffer()),
    [binary]: await Bun.file(join(cache, binary)).bytes(),
  };
  const names = [homedir(), ...(await replaced()).map(([from]) => from)];
  const hash = createHash("sha256");
  for (const [name, file] of Object.entries(files)) {
    const found = privatePath(file, names);
    if (found) throw Error(`${name} holds a path of this PC: ${found}`);
    hash.update(file);
  }
  const folder = `drawing-${hash.digest("hex").slice(0, 16)}`;
  for (const [name, file] of Object.entries(files))
    await Bun.write(join(output, folder, name), file);
  await page(`./${folder}/worker.js`);
  for (const name of await readdir(output))
    if (/^drawing-[0-9a-f]{16}$/.test(name) && name !== folder)
      await rm(join(output, name), { recursive: true });
}

/** What to replace in a page's code for it to use a worker */
export const define = (worker: string) => ({
  TOWN_WORKER: JSON.stringify(worker),
});

if (import.meta.main) {
  const [option, ...rest] = Bun.argv.slice(2);
  const modules: Record<string, Module> = {
    "": "release",
    "--dev": "dev",
    "--page": "last",
  };
  const module = modules[option ?? ""];
  try {
    if (!module || rest.length)
      throw Error("Usage: bun src/build.ts [--dev | --page]");
    const output = join(client, "dist");
    await buildClient(output, module, (worker) =>
      Bun.build({
        entrypoints: [join(client, "index.html")],
        outdir: output,
        naming: { chunk: "[name]-[hash].[ext]" },
        define: define(worker),
      }),
    );
  } catch (error) {
    console.error(error instanceof AggregateError ? error : String(error));
    process.exit(1);
  }
}
