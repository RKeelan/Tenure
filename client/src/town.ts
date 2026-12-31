import type { Subject } from "./detail";
import type {
  Catalogue,
  Mesh,
  Point,
  Site,
  Vector,
  Detail,
  Factors,
  Surface,
} from "./buildings";

export type MapFile = { path: string; width: number; height: number };
export interface Finish extends Surface {
  colour: Vector;
  emissive: Vector;
  strength: number;
  roughness: number;
  metalness: number;
  opacity: number;
  cutoff: number;
  alpha: string;
  wrap: string;
  baseColour?: MapFile;
  normal?: MapFile;
  orm?: MapFile;
}
type WorkRule = {
  draw:
    | { operation: "place"; part: string }
    | { operation: "repeat"; part: string; spacing: number; maximum: number }
    | { operation: "cover"; surface: string };
};
export interface Package extends Catalogue {
  id: string;
  materials: Catalogue["materials"] & { surfaces: Record<string, Finish> };
  works: Record<string, WorkRule>;
  landmarks: {
    models: Record<string, Record<Detail, Mesh> & { revision: string }>;
  };
}
export type Positioned = { position: Vector; axis: Point; scale: Vector };
export type Work =
  | {
      id: string;
      kind: string;
      ring: Point[];
      height: number;
      /** A river strip, with banks inside the first and third sides of its ring. */
      banks?: boolean;
    }
  | {
      id: string;
      kind: string;
      position: Vector;
      axis: Point;
      part?: string;
      market?: string;
      scale?: Vector;
      length?: number;
      width?: number;
    };

export interface Reservation {
  key: string;
  revision: string;
  owner: string;
  position: Vector;
  members: Record<
    string,
    { id: string; storeys: number; floor: number; area: number }
  >;
  threshold: {
    id: string;
    at: Vector;
    out: Point;
    serves: string[];
    stop: { along: string; side: "left" | "right"; offset: number };
  };
}
export interface Town {
  /** Target (east, elevation, north), then camera offset (east, up, south). */
  views?: Record<string, [number, number, number, number, number, number]>;
  markets?: { label: string; groups: string[] }[];
  finishes?: Factors;
  /** Kinds of structure to draw as plain blocks where no design fits them. */
  plain?: string[];
  /** Surfaces for the kinds of work that the tileset has no drawing for. */
  surfaces?: Record<string, string>;

  city: string;
  ruleset: string;
  terrain?: { surface: string; a: Vector[]; b: Vector[] }[];
  parcels?: {
    id: string;
    ring: Point[];
    use: string;
    structures: string[];
    access?: Point[];
    routes?: {
      structure: string;
      /** From the court door. A door beside its well has no other point. */
      path: Point[];
      gate?: Point;
      well?: string;
    }[];
    establishments: string[];
  }[];
  sites: Site[];
  works: Work[];
  reservations: Reservation[];
}

export function envelope(
  sites: Pick<Site, "ring" | "floor" | "height">[],
): Subject {
  const points = sites.flatMap((s) => s.ring);
  const east = points.map((p) => p[0]),
    north = points.map((p) => p[1]);
  const bottom = Math.min(...sites.map((s) => s.floor)),
    top = Math.max(...sites.map((s) => s.floor + s.height));
  return {
    min: [Math.min(...east), Math.min(...north), bottom],
    max: [Math.max(...east), Math.max(...north), top],
    height: top - bottom,
  };
}

export function locateWorks(pkg: Package, town: Town, detail: Detail) {
  const placements: { mesh: Mesh; part: Positioned; bounds: Subject }[] = [];
  const covers: {
    ring: Point[];
    surface: string;
    height: number;
    banks?: boolean;
  }[] = [];
  const reserved = new Set<string>();
  const failures: string[] = [];
  const ids = new Set(town.sites.map((s) => s.id));
  for (const plot of town.reservations) {
    const model = pkg.landmarks.models[plot.key];
    const members = Object.values(plot.members);
    if (
      !model ||
      model.revision !== plot.revision ||
      !members.every((m) => ids.has(m.id))
    ) {
      failures.push(plot.owner);
      continue;
    }
    for (const member of members) reserved.add(member.id);
    placements.push({
      bounds: envelope(
        town.sites.filter((s) => members.some((m) => m.id === s.id)),
      ),
      mesh: model[detail],
      part: { position: plot.position, axis: [1, 0], scale: [1, 1, 1] },
    });
  }
  for (const item of town.works) {
    const draw =
      "part" in item && item.part
        ? { operation: "place" as const, part: item.part }
        : pkg.works[item.kind]?.draw;
    if ("ring" in item) {
      const surface =
        draw?.operation === "cover"
          ? draw.surface
          : (town.surfaces?.[item.kind] ?? item.kind);
      if (!pkg.materials.surfaces[surface])
        throw Error(`Missing surface ${surface}`);
      covers.push({
        ring: item.ring,
        surface,
        height: item.height,
        banks: item.banks,
      });
      continue;
    }
    if (!draw || draw.operation === "cover")
      throw Error(`Missing work ${item.kind}`);
    const part = pkg.parts[draw.part],
      mesh = part?.[detail];
    if (!part || !mesh || !("path" in mesh))
      throw Error(`Missing mesh for ${item.id}`);
    const {
      position: [x, y, z],
      axis,
      length = 0,
      width = 0,
    } = item;
    const repeat = draw.operation === "repeat";
    if (repeat && !(length > 0 && width > 0))
      throw Error(`Invalid stretch ${item.id}`);
    const count = repeat
      ? Math.max(
          1,
          Math.round(length / draw.spacing),
          Math.ceil(length / draw.maximum),
        )
      : 1;
    const bay = length / count;
    const scale: Vector = repeat
      ? [bay / part.size[0], 1, width / part.size[2]]
      : (item.scale ?? [1, 1, 1]);
    for (let i = 0; i < count; i++) {
      const d = (i + 0.5 - count / 2) * bay;
      const position: Vector = [x + d * axis[0], y + d * axis[1], z];
      const [lo, hi] = part.clearance;
      const corners: Point[] = [];
      for (const u of [lo[0], hi[0]])
        for (const v of [lo[2], hi[2]])
          corners.push([
            position[0] + axis[0] * u * scale[0] + axis[1] * v * scale[2],
            position[1] + axis[1] * u * scale[0] - axis[0] * v * scale[2],
          ]);
      const height = (hi[1] - lo[1]) * scale[1];
      placements.push({
        mesh,
        part: { axis, scale, position },
        bounds: {
          ...envelope([{ ring: corners, floor: z + lo[1] * scale[1], height }]),
          height:
            item.kind === "decoration"
              ? Math.max(
                  height,
                  Math.min(
                    4,
                    Math.max(part.size[0] * scale[0], part.size[2] * scale[2]),
                  ),
                )
              : height,
          market: item.market,
        },
      });
    }
  }
  return { placements, covers, reserved, failures };
}
