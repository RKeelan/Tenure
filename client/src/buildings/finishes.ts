import { requireFit, word } from "./geometry";
import type { Catalogue, Factors, Roof, Rule, Site } from "./types";

type Names = Record<string, string>;
/** Replacements in the order they apply. Within a map they are simultaneous. */
export interface Swaps {
  parts: Names[];
  surfaces: Names[];
}
export function swap(maps: Names[], name: string) {
  return maps.reduce(
    (id, map) => (Object.hasOwn(map, id) ? (map[id] ?? id) : id),
    name,
  );
}

/**
 * The base-2 logarithm of 2³² / (word + 1) in units of 2⁻³². Whole numbers give the same result
 * in every browser, unlike `Math.log`.
 */
export function rarity(word: number) {
  const n = BigInt(word) + 1n;
  const whole = n.toString(2).length - 1;
  // A number from 1 up to 2 with 32 binary places. Each squaring yields one bit of its logarithm.
  let x = n << BigInt(32 - whole),
    log = BigInt(whole);
  for (let i = 0; i < 32; i++) {
    x = (x * x) >> 32n;
    log <<= 1n;
    if (x >> 33n) {
      x >>= 1n;
      log |= 1n;
    }
  }
  return (32n << 32n) - log;
}

function lookUp(catalogue: Catalogue, name: string) {
  return own(catalogue.library?.finishes ?? {}, name);
}

function own<T>(map: Record<string, T>, id: string) {
  return Object.hasOwn(map, id) ? map[id] : undefined;
}

/**
 * Choose a plan's finish for a structure. Each finish has a draw of its own, so adding, removing or
 * reweighting one, or changing its factor, moves structures only to or from that finish.
 */
export function chooseFinish(
  catalogue: Catalogue,
  site: Site,
  rule: Rule,
  factors: Factors = {},
) {
  if (!rule.finishes) return undefined;
  const entries = rule.finishes.flatMap((entry) => {
    const { finish: name, wall, roof } = entry;
    if (!lookUp(catalogue, name)) throw Error(`Unknown finish "${name}"`);
    if (wall?.includes(site.wall) === false) return [];
    if (roof?.includes(site.roof) === false) return [];
    const weight =
      own(entry.weights ?? {}, site.wealthBand ?? "") ?? entry.weight ?? 1;
    return [{ name, weight, factor: own(factors, name) ?? 100 }];
  });
  // A town that leaves out every finish of a plan gets the plan's own mix.
  const kept = entries.filter((entry) => entry.factor);
  let best: { name: string; score: bigint; weight: bigint } | undefined;
  for (const { name, weight: share, factor } of kept.length ? kept : entries) {
    const score = rarity(word(site.seed, `finish.${name}`)),
      weight = BigInt(share) * BigInt(factor || 100);
    // The least score / weight, compared without dividing.
    const lead = best ? best.score * weight - score * best.weight : 1n;
    if (!best || lead > 0n || (lead === 0n && name < best.name))
      best = { name, score, weight };
  }
  requireFit(best, "No finish suits the construction");
  return best.name;
}

/** A plan's replacements: its finish, then the states of the structure. */
export function swaps(
  catalogue: Catalogue,
  site: Site,
  rule: Rule,
  name?: string,
): Swaps {
  const finish = name === undefined ? undefined : lookUp(catalogue, name);
  const { vacant, derelict } = rule.states ?? {};
  const present = (maps: (Names | false | undefined)[]) =>
    maps.filter((map) => !!map);
  return {
    parts: present([finish?.parts, !!site.vacant && vacant]),
    surfaces: present([finish?.surfaces, !!site.derelict && derelict]),
  };
}

/**
 * The names in a town's factors that the package's library lacks. Drawing ignores them, since a town
 * must outlast a change to its tileset.
 */
export function unknownFinishes(catalogue: Catalogue, factors: Factors = {}) {
  return Object.keys(factors).filter((name) => !lookUp(catalogue, name));
}

/** Every plan in the building rules, with its place and the conditions of its rule. */
function* plans({ buildings }: Pick<Catalogue, "buildings">) {
  for (const [kind, rules] of Object.entries(buildings))
    for (const [i, rule] of rules.entries()) {
      const path = `/${kind}/${i}`;
      if (!("grades" in rule)) yield { plan: rule, path, when: rule.when };
      else
        for (const [j, { plan }] of rule.grades.entries())
          yield { plan, path: `${path}/grades/${j}/plan`, when: rule.when };
    }
}

/**
 * Faults in the building rules' weights by band of wealth: bands that the ruleset doesn't declare,
 * and weights for grades that aren't one for each grade.
 */
export function checkBands(
  catalogue: Pick<Catalogue, "buildings">,
  bands: string[],
) {
  const faults: string[] = [];
  const check = (weights: object | undefined, path: string) => {
    for (const band of Object.keys(weights ?? {}))
      if (!bands.includes(band))
        faults.push(`Unknown band "${band}" at ${path}/weights`);
  };
  for (const [kind, rules] of Object.entries(catalogue.buildings))
    for (const [i, rule] of rules.entries())
      if ("grades" in rule) {
        check(rule.weights, `/${kind}/${i}`);
        for (const [band, { length }] of Object.entries(rule.weights ?? {}))
          if (length !== rule.grades.length)
            faults.push(
              `Expected ${rule.grades.length} weights, found ${length}, at /${kind}/${i}/weights/${band}`,
            );
      }
  for (const { plan, path } of plans(catalogue))
    for (const [i, { weights }] of (plan.finishes ?? []).entries())
      check(weights, `${path}/finishes/${i}`);
  return faults;
}

/** Faults in a package's finishes, each with its place in the library or the building rules. */
export function checkFinishes(catalogue: Catalogue) {
  const { library, materials } = catalogue;
  const faults: string[] = [];
  const regions = new Map<string, Set<string>>();
  const uses = (surface: string, region: string) =>
    regions.set(surface, (regions.get(surface) ?? new Set()).add(region));
  for (const part of Object.values(catalogue.parts))
    for (const drawing of [part.near, part.middle])
      if ("region" in drawing) uses(drawing.surface, drawing.region);
  for (const { plan, path, when } of plans(catalogue)) {
    const band = (roof?: Roof) => roof?.band && uses(roof.surface, roof.band);
    band(plan.roof);
    band(plan.ranges?.rearRoof);
    const { finishes } = plan;
    if (!finishes) continue;
    const seen = new Set<string>();
    for (const [i, { finish }] of finishes.entries()) {
      const place = `"${finish}" at ${path}/finishes/${i}`;
      if (!lookUp(catalogue, finish)) faults.push(`Unknown finish ${place}`);
      if (seen.has(finish)) faults.push(`Repeated finish ${place}`);
      seen.add(finish);
    }
    for (const wall of when?.wall ?? Object.keys(materials.wall))
      for (const roof of when?.roof ?? Object.keys(materials.roof))
        if (
          !finishes.some(
            (f) =>
              (f.wall?.includes(wall) ?? true) &&
              (f.roof?.includes(roof) ?? true),
          )
        )
          faults.push(
            `No finish for ${wall} and ${roof} at ${path}/finishes: add one, or limit the rule's \`when\``,
          );
  }
  const shape = (id: string) => {
    const part = own(catalogue.parts, id);
    if (!part) return undefined;
    const { size, stretch, clearance } = part;
    return JSON.stringify([size, [...stretch].sort(), clearance]);
  };
  for (const [name, finish] of Object.entries(library?.finishes ?? {})) {
    for (const [from, to] of Object.entries(finish.parts ?? {})) {
      const place = `at /finishes/${name}/parts/${from}`;
      for (const id of [from, to])
        if (!shape(id)) faults.push(`Unknown part "${id}" ${place}`);
      if (shape(from) && shape(to) && shape(from) !== shape(to))
        faults.push(`"${to}" differs in size, stretch or clearance ${place}`);
    }
    for (const [from, to] of Object.entries(finish.surfaces ?? {})) {
      const place = `at /finishes/${name}/surfaces/${from}`;
      for (const id of [from, to])
        if (!own(materials.surfaces, id))
          faults.push(`Unknown surface "${id}" ${place}`);
      const target = own(materials.surfaces, to);
      const needed = [...(regions.get(from) ?? [])];
      if (target && !target.baseColour && needed.length)
        faults.push(`"${to}" has no base colour image for regions ${place}`);
      for (const region of needed)
        if (target && !own(target.regions ?? {}, region))
          faults.push(`"${to}" has no region "${region}" ${place}`);
    }
  }
  return faults;
}
