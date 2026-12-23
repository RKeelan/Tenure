import { swap } from "./finishes";
import { at, requireFit, sub } from "./geometry";
import type { Location } from "./openings";
import type { Attachment } from "./parts";
import type { Catalogue, Mesh, Point, Reduction, Site, Vector } from "./types";

export type Quad = [number, number, number, number];
export interface Vertex {
  p: Vector;
  uv?: Point;
  band?: Vector;
  opening?: Quad;
  lining?: Vector;
  tint?: Vector;
}
export interface Batch {
  surface: string;
  position: number[];
  normal: number[];
  uv: number[];
  tint: number[];
  skyVis: number[];
  band?: number[];
  opening?: number[];
  lining?: number[];
  indices: number[];
  features: { key: string; start: number; count: number }[];
}
export interface Instance {
  key: string;
  part: Attachment;
  mesh: Mesh;
  /** Shader parameters when a reveal is drawn on a prebuilt mouth. */
  reveal?: { depth: Point; lining: Vector };
}
export interface Drawing {
  origin: Vector;
  batches: Batch[];
  instances: Instance[];
  triangles: number;
  materials: string[];
  reductions: Reduction[];
}
export function vertex(p: Point, z: number, uv?: Point): Vertex {
  return { p: [...p, z], uv };
}
export function region(catalogue: Catalogue, surface: string, id: string) {
  const sheet = catalogue.materials.surfaces[surface];
  const rect = sheet?.regions?.[id],
    image = sheet?.baseColour;
  requireFit(rect && image, `Missing region ${id} on ${surface}`);
  const x = rect.origin[0] / image.width,
    y = 1 - (rect.origin[1] + rect.size[1]) / image.height;
  const w = rect.size[0] / image.width,
    h = rect.size[1] / image.height;
  return { x, y, w, h, repeat: rect.repeat };
}

export class Builder {
  private batches = new Map<string, Batch>();
  private instances: Instance[] = [];
  private materials = new Set<string>();
  private occurrences = new Map<string, number>();
  private origin: Vector;
  private count = 0;
  constructor(
    readonly site: Site,
    readonly catalogue: Catalogue,
    readonly reductions: Reduction[],
    private substitutions: Record<string, string>[] = [],
  ) {
    this.origin = [...at(site.ring, 0), site.floor];
  }
  key(role: string, loc: Partial<Location> = {}) {
    const prefix = [this.site.id, loc.range, loc.edge, loc.level, loc.bay, role]
      .map((v) => v ?? "-")
      .join("/");
    const n = this.occurrences.get(prefix) ?? 0;
    this.occurrences.set(prefix, n + 1);
    return `${prefix}/${n}`;
  }
  surface(id: string) {
    return swap(this.substitutions, id);
  }
  instance(
    key: string,
    part: Attachment,
    mesh: Mesh,
    reveal?: Instance["reveal"],
  ) {
    const bindings = Object.fromEntries(
      Object.entries(mesh.bindings).map(([k, v]) => [k, this.surface(v)]),
    );
    for (const id of Object.values(bindings)) this.materials.add(id);
    this.instances.push({ key, part, mesh: { ...mesh, bindings }, reveal });
    this.count += mesh.triangles;
  }
  /** Fan triangulation of one planar convex face. Positions stay double until rebased. */
  face(key: string, id: string, vertices: Vertex[]) {
    const surface = this.surface(id);
    const first = at(vertices, 0).p;
    const indices: number[] = [];
    let normal: Vector = [0, 0, 0];
    for (let i = 1; i < vertices.length - 1; i++) {
      const a = at(vertices, i).p,
        b = at(vertices, i + 1).p;
      const [x, y] = sub([a[0], a[1]], [first[0], first[1]]),
        z = a[2] - first[2];
      const u = b[0] - first[0],
        v = b[1] - first[1],
        w = b[2] - first[2];
      const n: Vector = [y * w - z * v, z * u - x * w, x * v - y * u];
      const len = Math.hypot(...n);
      if (len < 1e-10) continue;
      normal = [n[0] / len, n[1] / len, n[2] / len];
      indices.push(0, i, i + 1);
    }
    if (!indices.length) return;
    let batch = this.batches.get(surface);
    if (!batch) {
      batch = {
        surface,
        position: [],
        normal: [],
        uv: [],
        tint: [],
        skyVis: [],
        indices: [],
        features: [],
      };
      this.batches.set(surface, batch);
      this.materials.add(surface);
    }
    const offset = batch.skyVis.length;
    batch.features.push({
      key,
      start: batch.indices.length,
      count: indices.length,
    });
    for (const i of indices) batch.indices.push(i + offset);
    this.count += indices.length / 3;
    const repeat = this.catalogue.materials.surfaces[surface]?.repeat ?? [1, 1];
    for (const { p, uv, band, opening, lining, tint } of vertices) {
      const n = batch.skyVis.length;
      const x = p[0] - this.origin[0],
        y = p[1] - this.origin[1],
        z = p[2] - this.origin[2];
      batch.position.push(x, y, z);
      batch.normal.push(...normal);
      batch.uv.push(
        ...(uv ??
          (Math.abs(normal[2]) > 0.5
            ? [x / repeat[0], y / repeat[1]]
            : [(-x * normal[1] + y * normal[0]) / repeat[0], z / repeat[1]])),
      );
      batch.tint.push(...(tint ?? [1, 1, 1]));
      if (band) batch.band ??= Array(n * 3).fill(0);
      if (opening) {
        batch.opening ??= Array(n * 4).fill(0);
        batch.lining ??= Array(n * 3).fill(0);
      }
      batch.band?.push(...(band ?? [0, 0, 0]));
      batch.opening?.push(...(opening ?? [0, 0, 0, 0]));
      batch.lining?.push(...(lining ?? [0, 0, 0]));
      batch.skyVis.push(1);
    }
  }
  finish(): Drawing {
    return {
      origin: this.origin,
      batches: [...this.batches.values()],
      instances: this.instances,
      triangles: this.count,
      materials: [...this.materials],
      reductions: this.reductions,
    };
  }
}
