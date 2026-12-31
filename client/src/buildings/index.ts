import { drawParts } from "./draw-parts";
import { Builder, type Drawing, vertex } from "./drawing";
import { chooseFinish, type Swaps, swaps } from "./finishes";
import { type Footprint, matches, orient, sides } from "./footprint";
import { at, draw, micro, Rejection, requireFit, weighted } from "./geometry";
import { resolveRows } from "./library";
import { eligible, planOpenings } from "./openings";
import { planParts, wallPoint } from "./parts";
import { planRanges } from "./ranges";
import { cap, drawShell, foundation } from "./shell";
import type {
  Catalogue,
  Detail,
  Factors,
  Reduction,
  Rule,
  Site,
  When,
} from "./types";

export type * from "./types";
export type { Batch, Drawing, Instance } from "./drawing";
export type { Attachment } from "./parts";
export type { Opening, Balcony } from "./openings";
export type { Side, Span } from "./footprint";
export type { Floor, Range, RoofPlan } from "./ranges";
export { checkBands, checkFinishes, unknownFinishes } from "./finishes";
export { roofHeight } from "./ranges";

export interface Diagnostic {
  owner: string;
  kind: string;
  seed: number;
  reason: string;
  rule?: number;
  grade?: number;
  finish?: string;
  storeys?: number;
  feature?: string;
  counts?: Record<Detail, { triangles: number; materials: number }>;
}
export interface Building {
  mode: "planned" | "massing" | "omitted";
  site: Site;
  diagnostics: Diagnostic[];
  plan?: ReturnType<typeof plan>;
  near?: Drawing;
  middle?: Drawing;
}
function counts(f: Footprint, rule: Rule, when?: When) {
  const { storeys, permitted } = f.site;
  const [min, max] =
    storeys !== undefined ? [storeys, storeys] : (permitted ?? [1, 0]);
  const result: { count: number; delta: number }[] = [];
  for (
    let count = Math.max(min, when?.storeys?.[0] ?? 1, rule.storeys.length);
    count <= Math.min(max, when?.storeys?.[1] ?? max);
    count++
  ) {
    if (!at(rule.storeys, -1).repeat && count > rule.storeys.length) break;
    let delta = 0;
    if (!storeys) {
      try {
        const { roof } = at(planRanges(f, rule, count, true), 0);
        delta = micro(
          Math.abs(roof.eaves + roof.rise - f.site.floor - f.site.height),
        );
      } catch (e) {
        if (!(e instanceof Rejection)) throw e;
        delta = Infinity;
      }
    }
    result.push({ count, delta });
  }
  return result
    .sort((a, b) => a.delta - b.delta || a.count - b.count)
    .map((c) => c.count);
}
function plan(
  catalogue: Catalogue,
  f: Footprint,
  rule: Rule,
  count: number,
  ruleIndex: number,
  grade: number | undefined,
  finish: string | undefined,
  swaps: Swaps,
) {
  const ranges = planRanges(f, rule, count);
  const layOut = (site: Site) => {
    const { openings, galleries } = planOpenings(
      catalogue,
      site,
      rule,
      ranges,
      swaps,
    );
    const parts = planParts(catalogue, f, rule, ranges, openings, swaps);
    return {
      ruleIndex,
      grade,
      finish,
      count,
      ranges,
      openings,
      galleries,
      parts,
    };
  };
  try {
    return layOut(f.site);
  } catch (e) {
    const { courtDoor, courtDoorOptional } = f.site;
    if (!(e instanceof Rejection) || !courtDoor || !courtDoorOptional) throw e;
    return {
      ...layOut({ ...f.site, courtDoor: undefined }),
      courtDoorOmitted: true,
    };
  }
}
function drawLevel(
  catalogue: Catalogue,
  site: Site,
  rule: Rule,
  p: ReturnType<typeof plan>,
  detail: Detail,
  swaps: Swaps,
) {
  const limits = { ...catalogue.limits, ...rule.limits };
  const reductions: Reduction[] = [];
  for (let i = 0; ; i++) {
    const builder = new Builder(site, catalogue, reductions, swaps.surfaces);
    drawShell(builder, p.ranges, p.openings, p.galleries);
    drawParts(builder, p.parts, detail);
    const drawing = builder.finish();
    const fits =
      drawing.triangles <= limits[detail] &&
      drawing.materials.length <= limits.materials;
    const next = rule.reductions?.[i];
    if (fits || !next) return { drawing, fits };
    reductions.push(next);
  }
}

function massing(
  catalogue: Catalogue,
  f: Footprint,
  diagnostics: Diagnostic[],
): Building {
  const { site, outline } = f;
  const b = new Builder(site, catalogue, []);
  const wall = catalogue.materials.wall[site.wall] ?? catalogue.fallback.wall;
  // A structure without a roof, such as a town wall, has a top like its walls.
  const roof = site.roof
    ? (catalogue.materials.roof[site.roof] ?? catalogue.fallback.roof)
    : wall;
  const top = site.floor + site.height;
  const walls = sides(f, [outline], 0);
  for (const s of walls) {
    foundation(b, s, wall);
    b.face(b.key("wall", { edge: at(s.spans, 0).edge }), wall, [
      vertex(s.a, site.floor),
      vertex(s.b, site.floor),
      vertex(s.b, top),
      vertex(s.a, top),
    ]);
  }
  const standing = !site.stage || site.stage === "standing";
  cap(b, outline, top, standing ? roof : wall, b.key("cap"));
  if (standing)
    for (const { match } of site.entrances ?? []) {
      const street = match && site.streets?.[match.street];
      if (
        !match ||
        !street ||
        match.distance < street.start ||
        match.distance > street.end
      )
        continue;
      const side = walls.find((s) =>
        s.spans.some((v) => v.street === match.street),
      );
      const span = side?.spans.find(
        (v) =>
          v.street === match.street &&
          v.offsets &&
          match.distance >= Math.min(...v.offsets) &&
          match.distance <= Math.max(...v.offsets),
      );
      if (!side || !span?.offsets) continue;
      const d = span.start + Math.abs(match.distance - span.offsets[0]);
      const available = eligible(side, "open", site.floor).find(
        (v) => d >= v.start && d <= v.end,
      );
      if (!available) continue;
      const w = Math.min(0.45, d - available.start, available.end - d);
      if (micro(w) <= 0) continue;
      const a = wallPoint(side, d - w, 0.002),
        c = wallPoint(side, d + w, 0.002);
      const height = Math.min(top, site.floor + 2);
      b.face(
        b.key("entrance", { edge: street.edge }),
        wall,
        [
          vertex(a, site.floor),
          vertex(c, site.floor),
          vertex(c, height),
          vertex(a, height),
        ].map((p) => ({ ...p, tint: [0.3, 0.3, 0.3] })),
      );
    }
  const drawing = b.finish();
  return { mode: "massing", site, diagnostics, near: drawing, middle: drawing };
}

/**
 * Generate both drawings in one operation. No city, camera or asset loader is required.
 *
 * Don't edit the catalogue's rules or the library's row lists in place, because rules that name
 * lists are resolved once. To change them, replace `buildings` or `library` with a new object.
 *
 * `factors` are the town's percentages of the plans' weights for finishes.
 */
export function generateBuilding(
  source: Catalogue,
  site: Site,
  factors?: Factors,
): Building {
  const catalogue = { ...source, buildings: resolveRows(source) };
  const diagnostics: Diagnostic[] = [];
  const owner = { owner: site.id, kind: site.kind, seed: site.seed };
  const skipped: Building = { mode: "omitted", site, diagnostics };
  if (
    site.height <= 0 ||
    site.stage === "removed" ||
    site.stage === "unstarted"
  )
    return skipped;
  let f: Footprint;
  try {
    f = orient(site);
  } catch (e) {
    if (!(e instanceof Rejection)) throw e;
    diagnostics.push({ ...owner, reason: e.message });
    return skipped;
  }
  if (site.stage === "construction" || site.stage === "ruin")
    return massing(catalogue, f, diagnostics);
  const candidates = catalogue.buildings[site.kind] ?? [];
  if (!candidates.length)
    diagnostics.push({ ...owner, reason: "No rule for this kind" });
  for (const [index, candidate] of candidates.entries()) {
    const info: Diagnostic = { ...owner, rule: index, reason: "" };
    try {
      requireFit(
        matches(f, candidate.when),
        "Site or construction does not match",
      );
      let rule: Rule;
      if ("grades" in candidate) {
        const weights =
          candidate.weights?.[site.wealthBand ?? ""] ??
          candidate.grades.map((g) => g.weight);
        info.grade = weighted(weights, draw(site.seed, "grade"));
        rule = at(candidate.grades, info.grade).plan;
      } else rule = candidate;
      const finish = chooseFinish(catalogue, site, rule, factors);
      if (finish !== undefined) info.finish = finish;
      const maps = swaps(catalogue, site, rule, finish);
      const options = counts(f, rule, candidate.when);
      requireFit(options.length, "No permitted storey count");
      for (const count of options) {
        const attempt = { ...info, storeys: count };
        try {
          const p = plan(
            catalogue,
            f,
            rule,
            count,
            index,
            info.grade,
            finish,
            maps,
          );
          const near = drawLevel(catalogue, site, rule, p, "near", maps),
            middle = drawLevel(catalogue, site, rule, p, "middle", maps);
          if (near.fits && middle.fits)
            return {
              mode: "planned",
              plan: p,
              site,
              diagnostics,
              near: near.drawing,
              middle: middle.drawing,
            };
          const failed = near.fits ? middle.drawing : near.drawing;
          const measure = (d: Drawing) => ({
            triangles: d.triangles,
            materials: d.materials.length,
          });
          diagnostics.push({
            ...attempt,
            reason: "Drawing exceeds budget",
            feature:
              failed.instances.at(-1)?.key ??
              failed.batches.at(-1)?.features.at(-1)?.key,
            counts: {
              near: measure(near.drawing),
              middle: measure(middle.drawing),
            },
          });
        } catch (e) {
          if (!(e instanceof Rejection)) throw e;
          diagnostics.push({ ...attempt, reason: e.message });
        }
      }
    } catch (e) {
      if (!(e instanceof Rejection)) throw e;
      diagnostics.push({ ...info, reason: e.message });
    }
  }
  return massing(catalogue, f, diagnostics);
}
