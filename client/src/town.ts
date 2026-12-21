import type {
  Catalogue,
  Mesh,
  Point,
  Site,
  Vector,
  Detail,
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
  | { id: string; kind: string; ring: Point[]; height: number }
  | {
      id: string;
      kind: string;
      position: Vector;
      axis: Point;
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
  city: string;
  ruleset: string;
  sites: Site[];
  works: Work[];
  reservations: Reservation[];
}

export function locateWorks(pkg: Package, town: Town, detail: Detail) {
  const placements: { mesh: Mesh; part: Positioned }[] = [];
  const covers: { ring: Point[]; surface: string; height: number }[] = [];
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
      mesh: model[detail],
      part: { position: plot.position, axis: [1, 0], scale: [1, 1, 1] },
    });
  }
  for (const item of town.works) {
    const draw = pkg.works[item.kind]?.draw;
    if ("ring" in item) {
      const surface = draw?.operation === "cover" ? draw.surface : item.kind;
      if (!pkg.materials.surfaces[surface])
        throw Error(`Missing surface ${surface}`);
      covers.push({ ring: item.ring, surface, height: item.height });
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
      : [1, 1, 1];
    for (let i = 0; i < count; i++) {
      const d = (i + 0.5 - count / 2) * bay;
      placements.push({
        mesh,
        part: { axis, scale, position: [x + d * axis[0], y + d * axis[1], z] },
      });
    }
  }
  return { placements, covers, reserved, failures };
}
