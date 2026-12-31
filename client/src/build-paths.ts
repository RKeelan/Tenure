import { join } from "node:path";

/** Where wasm-pack leaves the module */
export const cache = join(
  import.meta.dir,
  "../node_modules/.cache/tenure-town-wasm",
);
/** Code can have two backslashes for each one of a path. */
const slashes = (text: string) => text.replaceAll(/[\\/]+/g, "/");
/**
 * The first path of the PC that built it in a file, if there is one: a home
 * folder, Cargo's folder for the source of crates, or one in `folders`.
 */
export function privatePath(file: Uint8Array, folders: string[] = []) {
  const text = slashes(new TextDecoder().decode(file));
  const [found] =
    /\/(home|Users|root)\/[\p{L}\p{M}\p{N}._~-]+|[\p{L}\p{M}\p{N}.:_~/-]*registry\/src/iu.exec(
      text,
    ) ?? [];
  return (
    found ?? folders.find((folder) => text.includes(slashes(`${folder}/`)))
  );
}
