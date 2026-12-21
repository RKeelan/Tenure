import type { Point, Site, Street } from "./buildings";
import type { Reservation, Town, Work } from "./town";
import settlement from "../../rulesets/high-medieval-france/settlements.json";

type Stop = { along: string; offset: number; side: Street["side"] };
interface Structure {
  id: string;
  parcel: string;
  kind: string;
  footprint: Point[];
  height: number;
  entrances?: Stop[];
  roof?: string;
  wall?: string;
}
type Wall = {
  id: string;
  kind: "town-wall";
  line: [Point, Point];
  width: number;
};
type Gate = {
  id: string;
  kind: "gate";
  on: { along: string; side: "centre"; offset: number };
};
type Tower = { id: string; kind: "tower"; at: Point };
export interface Fixture {
  city: string;
  seeds: Record<string, number>;
  reservations: Reservation[];
  layers: {
    structures: Structure[];
    parcels: {
      id: string;
      ring: Point[];
      frontage: {
        along: string;
        from: number;
        to: number;
        side: Street["side"];
      }[];
    }[];
    "street-nodes": { id: string; at: Point }[];
    "street-segments": {
      id: string;
      from: string;
      to: string;
      width: number;
      works?: string[];
    }[];
    fortifications: (Wall | Gate | Tower)[];
    water: (
      | { id: string; kind: "river"; line: [Point, Point]; width: number }
      | { id: string; kind: "well"; at: Point }
    )[];
  };
}
const metres = ([x, y]: Point): Point => [x / 10, y / 10];
const rectangle = (x: number, y: number, u: number, v: number): Point[] => [
  [x, y],
  [u, y],
  [u, v],
  [x, v],
];
function at<T>(a: T[], i: number): T {
  const value = a[i];
  if (value === undefined) throw Error(`Missing vertex ${i}`);
  return value;
}
function byId<T extends { id: string }>(items: T[]) {
  const map = new Map(items.map((i) => [i.id, i]));
  return (id: string) => {
    const item = map.get(id);
    if (!item) throw Error(`Unknown feature ${id}`);
    return item;
  };
}

// Ordinary lots face eastbound roads. On the south side of the road
// the building's north edge runs in the opposite direction.
export function project({ city, layers, seeds, reservations }: Fixture): Town {
  const node = byId(layers["street-nodes"]),
    segment = byId(layers["street-segments"]),
    parcel = byId(layers.parcels);
  const member = new Map(
    reservations.flatMap((r) =>
      Object.values(r.members).map((m) => [m.id, m] as const),
    ),
  );
  const works: Work[] = [],
    sites: Site[] = [];
  const cover = (id: string, kind: string, ring: Point[], height: number) =>
    works.push({ id, kind, ring, height });
  for (const s of layers.structures) {
    const { id, kind } = s,
      ring = s.footprint.map(metres);
    if (kind === "cemetery" || kind === "market-place") {
      cover(id, kind, ring, 0.012);
      continue;
    }
    const form = settlement.works.find((w) => w.id === kind)?.form;
    const seed = seeds[id];
    if (!form?.wall || !form.roof || seed === undefined)
      throw Error(`Missing design ${id}`);
    const m = member.get(id);
    const site: Site = {
      id,
      kind,
      seed,
      ring,
      height: s.height / 100,
      floor: m?.floor ?? 0,
      wall: s.wall ?? form.wall.default,
      roof: s.roof ?? form.roof.default,
    };
    sites.push(site);
    if (m) {
      site.storeys = m.storeys;
      continue;
    }
    const lot = parcel(s.parcel),
      span = at(lot.frontage, 0),
      road = segment(span.along);
    if (kind === "market-hall")
      cover(`${id}-paving`, "market-place", lot.ring.map(metres), 0.012);
    const reverse = span.side === "right";
    const [x, y] = at(ring, 0),
      [u, v] = at(ring, 2),
      width = u - x,
      depth = v - y;
    const [a, b] = metres(at(lot.ring, 0)),
      [c, d] = metres(at(lot.ring, 2));
    if (x !== a || u !== c || (reverse ? v !== d : y !== b))
      throw Error(`Expected a flush grid lot ${id}`);
    const front = reverse ? 2 : 0,
      back = reverse ? 0 : 2,
      yard = reverse ? y - b : d - v;
    const margins: Point = [0, road.width / 10];
    site.streets = [
      {
        edge: front,
        start: 0,
        end: width,
        segment: road.id,
        side: span.side,
        piece: 0,
        margins,
        paving: road.works?.includes("paving") ? margins : undefined,
      },
    ];
    site.entrances = (s.entrances ?? []).map((stop) => ({
      stop: { segment: stop.along, side: stop.side, offset: stop.offset / 10 },
      match: {
        street: 0,
        distance:
          (reverse ? span.to - stop.offset : stop.offset - span.from) / 10,
      },
    }));
    site.permitted = [form.storeys.least, form.storeys.most.value];
    site.shared = [];
    site.projections = [
      { edge: front, start: 0, end: width, distance: [1.5, 1.5], above: 0 },
    ];
    if (yard > 0) {
      site.courtFaces = [{ edge: back, start: 0, end: width }];
      const level = kind === "mill" ? -0.3 : 0;
      site.projections.push({
        edge: back,
        start: 0,
        end: width,
        distance: [yard, yard],
        above: level,
        ground: level,
      });
    }
    for (const edge of [1, 3]) {
      const neighbour = layers.structures.find((other) => {
        if (
          other === s ||
          member.has(other.id) ||
          other.kind === "cemetery" ||
          other.kind === "market-place"
        )
          return false;
        const lo = at(other.footprint, 0),
          hi = at(other.footprint, 2);
        return (
          (edge === 1
            ? lo[0] === at(s.footprint, 2)[0]
            : hi[0] === at(s.footprint, 0)[0]) &&
          lo[1] < v * 10 &&
          hi[1] > y * 10
        );
      });
      if (neighbour) {
        const lo = Math.max(y, at(neighbour.footprint, 0)[1] / 10),
          hi = Math.min(v, at(neighbour.footprint, 2)[1] / 10);
        site.shared.push({
          edge,
          start: edge === 1 ? lo - y : v - hi,
          end: edge === 1 ? hi - y : v - lo,
          top: neighbour.height / 100,
        });
      } else
        site.projections.push({
          edge,
          start: 0,
          end: depth,
          distance: [1.5, 1.5],
          above: 0,
        });
    }
  }
  for (const road of layers["street-segments"]) {
    const [x, y] = metres(node(road.from).at),
      [u, v] = metres(node(road.to).at);
    const width = road.width / 10,
      h = width / 2;
    if (road.works?.includes("bridge")) {
      const length = Math.hypot(u - x, v - y);
      works.push({
        id: road.id,
        kind: "bridge",
        position: [(x + u) / 2, (y + v) / 2, 0.02],
        axis: [(u - x) / length, (v - y) / length],
        length,
        width,
      });
    } else {
      const paved = road.works?.includes("paving");
      const ring =
        x === u ? rectangle(x - h, y, x + h, v) : rectangle(x, y - h, u, v + h);
      cover(road.id, paved ? "paving" : "earth", ring, paved ? 0.02 : 0.01);
    }
  }
  for (const w of layers.water) {
    if (w.kind === "well") {
      const [x, y] = metres(w.at);
      for (const site of sites) {
        const east = site.ring.map((p) => p[0]),
          north = site.ring.map((p) => p[1]);
        if (
          x >= Math.min(...east) - 1 &&
          x <= Math.max(...east) + 1 &&
          y >= Math.min(...north) - 1 &&
          y <= Math.max(...north) + 1
        )
          throw Error(`Well ${w.id} overlaps ${site.id}`);
      }
      works.push({
        id: w.id,
        kind: w.kind,
        position: [...metres(w.at), 0.02],
        axis: [1, 0],
      });
    } else {
      const [x, y] = metres(w.line[0]),
        [u] = metres(w.line[1]),
        h = w.width / 20;
      cover(w.id, "water", rectangle(x, y - h, u, y + h), -5.95);
      cover("north-bank", "ground", rectangle(x, y + h, u, 1500), -0.04);
      cover("south-bank", "ground", rectangle(x, -1500, u, y - h), -0.04);
    }
  }
  for (const w of layers.fortifications) {
    if (w.kind === "tower")
      works.push({
        id: w.id,
        kind: w.kind,
        position: [...metres(w.at), 0],
        axis: [1, 0],
      });
    if (w.kind !== "town-wall") continue;
    const [x, y] = metres(w.line[0]),
      [u, v] = metres(w.line[1]),
      total = Math.hypot(u - x, v - y);
    const axis: Point = [(u - x) / total, (v - y) / total];
    const position = (d: number): [number, number, number] => [
      x + d * axis[0],
      y + d * axis[1],
      0,
    ];
    let start = 0;
    const stretch = (end: number) => {
      if (end <= start) throw Error(`Invalid wall opening ${w.id}`);
      works.push({
        id: `${w.id}-${Math.round(start * 100)}`,
        kind: w.kind,
        position: position((start + end) / 2),
        axis,
        length: end - start,
        width: w.width / 10,
      });
    };
    // The survey ends the curtain at the two gate tower axes, even if
    // the drawing of the gate is unavailable.
    const gates = layers.fortifications.filter(
      (g): g is Gate => g.kind === "gate" && g.on.along === w.id,
    );
    for (const gate of gates.sort((a, b) => a.on.offset - b.on.offset)) {
      const d = gate.on.offset / 10;
      stretch(d - 5.86);
      works.push({ id: gate.id, kind: gate.kind, position: position(d), axis });
      start = d + 5.86;
    }
    stretch(total);
  }
  return { city, ruleset: "high-medieval-france", sites, works, reservations };
}
