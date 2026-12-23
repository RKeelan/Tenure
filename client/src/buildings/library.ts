import type { Catalogue, NamedRule, Rule } from "./types";

type Buildings<R> = Catalogue<R>["buildings"];
const cache = new WeakMap<
  Buildings<NamedRule>,
  { library: Catalogue["library"]; buildings: Buildings<Rule> }
>();

function written(rule: NamedRule): rule is Rule {
  return !rule.rows?.some((row) => typeof row === "string");
}
function plain(buildings: Buildings<NamedRule>): buildings is Buildings<Rule> {
  return Object.values(buildings).every((rules) =>
    rules.every((rule) =>
      "grades" in rule
        ? rule.grades.every((g) => written(g.plan))
        : written(rule),
    ),
  );
}

/**
 * A catalogue's rules, with each name of a row list replaced by the library's rows. The result is
 * kept for as long as the catalogue has the same `buildings` and `library` objects.
 */
export function resolveRows(catalogue: Catalogue): Buildings<Rule> {
  const { buildings, library } = catalogue;
  if (plain(buildings)) return buildings;
  const known = cache.get(buildings);
  if (known && known.library === library) return known.buildings;
  const lists = library?.rows ?? {};
  const unknown: string[] = [];
  const expand = (rule: NamedRule, path: string): Rule => ({
    ...rule,
    rows: rule.rows?.flatMap((row, i) => {
      if (typeof row !== "string") return [row];
      const list = Object.hasOwn(lists, row) ? lists[row] : undefined;
      if (!list) unknown.push(`"${row}" at ${path}/rows/${i}`);
      // Openings identify their row by object, so each use needs its own.
      return (list ?? []).map((r) => ({ ...r }));
    }),
  });
  const resolved = Object.fromEntries(
    Object.entries(buildings).map(([kind, rules]) => [
      kind,
      rules.map((rule, i) => {
        const path = `/${kind}/${i}`;
        if (!("grades" in rule)) return expand(rule, path);
        const grades = rule.grades.map((grade, j) => ({
          ...grade,
          plan: expand(grade.plan, `${path}/grades/${j}/plan`),
        }));
        return { ...rule, grades };
      }),
    ]),
  );
  if (unknown.length) throw Error(`Unknown row lists: ${unknown.join(", ")}`);
  cache.set(buildings, { library, buildings: resolved });
  return resolved;
}
