/** How the recorders write what they record. */
import { mkdirSync, writeFileSync } from "node:fs";

/**
 * JSON that loses nothing of a number. A number that isn't finite is written as its name in a
 * string, and a negative zero as `-0.0`. Each object in a list has a line of its own.
 */
export function json(value: unknown): string {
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

const bits = new DataView(new ArrayBuffer(8));
/** A hash of a list as it would be written. The tests work it out in the same way. */
export function digest(list: unknown[]) {
  let hash = 0xcbf29ce484222325n;
  const add = (n: number) => {
    bits.setFloat64(0, n);
    hash = BigInt.asUintN(64, (hash ^ bits.getBigUint64(0)) * 0x100000001b3n);
    hash ^= hash >> 32n;
  };
  const visit = (value: unknown) => {
    if (typeof value === "number" && Number.isFinite(value)) add(value);
    else if (Array.isArray(value)) {
      add(value.length);
      value.forEach(visit);
    } else if (value === undefined || value === null) add(-1);
    else {
      const text = new TextEncoder().encode(String(value));
      add(text.length);
      text.forEach(add);
    }
  };
  visit(list);
  return hash.toString(16);
}
