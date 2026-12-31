/** How the recorders write what they record. */
import { mkdirSync, writeFileSync } from "node:fs";

/**
 * JSON that loses nothing of a number. A number that isn't finite is written as its name in a
 * string, and a negative zero as `-0.0`. Each object in a list has a line of its own.
 */
function json(value: unknown): string {
  if (typeof value === "number") {
    if (Object.is(value, -0)) return "-0.0";
    return Number.isFinite(value) ? `${value}` : `"${value}"`;
  }
  if (Array.isArray(value)) {
    const objects = value.some((v) => v?.constructor === Object);
    return `[${value.map(json).join(objects ? ",\n" : ",")}]`;
  }
  if (typeof value !== "object" || value === null)
    return JSON.stringify(value ?? null);
  const known = Object.entries(value).filter(([, v]) => v !== undefined);
  return `{${known.map(([k, v]) => `${JSON.stringify(k)}:${json(v)}`).join(",")}}`;
}

export function write(folder: string, name: string, value: object) {
  mkdirSync(folder, { recursive: true });
  writeFileSync(`${folder}/${name}.json`, `${json(value)}\n`);
}
