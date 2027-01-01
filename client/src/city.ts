import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { distance } from "./access";
import type { Point } from "./buildings";
import {
  at,
  left,
  length,
  move,
  sub,
  textWord,
  unit,
} from "./buildings/geometry";
import { metres, type Fixture } from "./project";

type Layers = Fixture["layers"];
type Block = NonNullable<Fixture["blocks"]>[number];
/** A record of the water layer. Lines, points and widths are in decimetres. */
export interface Water {
  id: string;
  kind: string;
  /** The kinds of work that stand on it. A pipe underground has none. */
  works?: string[];
  line?: [Point, Point];
  width?: number;
  at?: Point;
}

/** Read the authored layers of a checked-in city that a view of it needs. */
export async function readCity(
  name: string,
  cities = resolve(import.meta.dir, "../../cities"),
) {
  async function layer<T>(layer: string): Promise<T[]> {
    const file = join(cities, name, "authored", `${layer}.jsonl`);
    const lines = (await readFile(file, "utf8"))
      .split("\n")
      .filter((l) => l.trim());
    return lines.map((l) => JSON.parse(l));
  }
  return {
    structures: await layer<Layers["structures"][number]>("structures"),
    establishments:
      await layer<NonNullable<Layers["establishments"]>[number]>(
        "establishments",
      ),
    parcels: await layer<Layers["parcels"][number]>("parcels"),
    "street-nodes": await layer<Layers["street-nodes"][number]>("street-nodes"),
    "street-segments":
      await layer<Layers["street-segments"][number]>("street-segments"),
    fortifications:
      await layer<Layers["fortifications"][number]>("fortifications"),
    water: await layer<Water>("water"),
  };
}

/** The visual seed of each structure of a city. */
export function visualSeeds(city: string, structures: { id: string }[]) {
  return Object.fromEntries(
    structures.map(({ id }) => [id, textWord(`${city}/${id}`)]),
  );
}

/** A rectangle of a width along a line. */
function strip([a, b]: [Point, Point], width: number): Point[] {
  const n = left(unit(sub(b, a)));
  return [
    move(a, n, -width / 2),
    move(b, n, -width / 2),
    move(b, n, width / 2),
    move(a, n, width / 2),
  ];
}
/** A rectangle around a point, `size` along the axis and `depth` across it. */
function around(p: Point, axis: Point, size: number, depth: number) {
  return strip([move(p, axis, -size / 2), move(p, axis, size / 2)], depth);
}

// A city's data has no heights for its fortifications or waterworks, and no
// sizes for those at a point. Heights are in metres and the rest in decimetres.
const wallHeight = 6,
  towerHeight = 9,
  towerSize = 50,
  aqueductHeight = 5;
/** The two towers of a gate, and how far the middle of each is from the gate's. */
const gateTower = { size: 40, depth: 45, offset: 75 };
/** Works at a point, by kind. The size is along the street. */
const sizes: Record<string, { size: number; depth: number; height: number }> = {
  well: { size: 14, depth: 14, height: 0.9 },
  "public-well": { size: 20, depth: 20, height: 0.9 },
  fountain: { size: 30, depth: 18, height: 1.1 },
  "water-tower": { size: 22, depth: 22, height: 6 },
  "distribution-tank": { size: 50, depth: 50, height: 3.5 },
};

/** Plain blocks for a city's walls, towers and gates. */
export function fortificationBlocks(items: Layers["fortifications"]): Block[] {
  return items.flatMap((item): Block[] => {
    const { id, kind } = item;
    if (kind === "tower") {
      const ring = around(item.at, [1, 0], towerSize, towerSize);
      return [{ id, kind, ring: ring.map(metres), height: towerHeight }];
    }
    if (kind === "gate") {
      const wall = items.find((w) => w.id === item.on.along);
      if (wall?.kind !== "town-wall") throw Error(`Gate ${id} has no wall`);
      const [a, b] = wall.line;
      const axis = unit(sub(b, a));
      const { size, depth, offset } = gateTower;
      return [-1, 1].map((side) => {
        const middle = move(a, axis, item.on.offset + side * offset);
        return {
          id: `${id}-${side < 0 ? "a" : "b"}`,
          kind,
          ring: around(middle, axis, size, depth).map(metres),
          height: towerHeight,
        };
      });
    }
    // The wall stops at the gate towers.
    const [a, b] = item.line;
    const axis = unit(sub(b, a));
    const gates = items
      .flatMap((g) => (g.kind === "gate" && g.on.along === id ? [g.on] : []))
      .map((on) => on.offset)
      .sort((a, b) => a - b);
    const starts = [0, ...gates.map((d) => d + gateTower.offset)],
      ends = [...gates.map((d) => d - gateTower.offset), length(sub(b, a))];
    return starts.map((start, i) => ({
      id: `${id}-${i}`,
      kind,
      ring: strip(
        [move(a, axis, start), move(a, axis, at(ends, i))],
        item.width,
      ).map(metres),
      height: wallHeight,
    }));
  });
}

/** Plain blocks for a city's waterworks above ground. */
export function waterBlocks(
  items: Water[],
  layers: Pick<Layers, "structures" | "street-nodes" | "street-segments">,
): Block[] {
  const node = new Map(layers["street-nodes"].map((n) => [n.id, n.at]));
  const roads = layers["street-segments"].flatMap((r): [Point, Point][] => {
    const a = node.get(r.from),
      b = node.get(r.to);
    return a && b ? [[a, b]] : [];
  });
  const buildings = layers.structures.filter((s) => s.height > 0);
  return items.flatMap((item): Block[] => {
    const { id, kind, works, line } = item;
    if (!works?.length) return [];
    if (line) {
      if (!item.width) throw Error(`Missing width of ${id}`);
      const ring = strip(line, item.width).map(metres);
      return [{ id, kind, ring, height: aqueductHeight }];
    }
    const form = sizes[kind];
    if (!item.at || !form) throw Error(`Missing size of ${kind} ${id}`);
    const { size, depth, height } = form;
    let axis: Point = [1, 0],
      middle = item.at;
    // One recorded against or inside a building stands in the nearest street,
    // beside the building.
    if (buildings.some((b) => distance(middle, b.footprint) < depth / 2)) {
      const [road] = roads.toSorted(
        (a, b) => distance(middle, a) - distance(middle, b),
      );
      if (road) {
        const [a, b] = road;
        axis = unit(sub(b, a));
        const n = left(axis),
          d = sub(a, middle);
        const side = Math.sign(n[0] * d[0] + n[1] * d[1]);
        middle = move(middle, n, side * (depth / 2 + 1));
      }
    }
    const ring = around(middle, axis, size, depth).map(metres);
    return [{ id, kind, ring, height }];
  });
}
