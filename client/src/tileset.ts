import { join } from "node:path";
import Ajv from "ajv/dist/2020";
import schema from "../../schema/tileset-v1.json";
import type { Ruleset } from "./project";
import type { Package } from "./town";

/**
 * Read and validate the catalogues of a tileset, which has to be for the given
 * ruleset. `landmarks` is the path of its landmark catalogue.
 */
export async function readTileset(
  folder: string,
  ruleset: Ruleset,
): Promise<{ pkg: Package; landmarks: string }> {
  const read = (name: string) => Bun.file(join(folder, name)).json();
  const ajv = new Ajv().addSchema(schema, "tileset");
  const manifest = await read("tileset.json");
  if (!ajv.validate(schema, manifest)) throw Error(ajv.errorsText());
  if (manifest.id !== ruleset.id)
    throw Error(
      `Expected a tileset for ${ruleset.id}, but this one is for ${manifest.id}`,
    );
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
  return { pkg: data, landmarks: join(folder, manifest.landmarks) };
}
