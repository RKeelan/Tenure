import {
  at,
  cross,
  dot,
  edge,
  inside,
  left,
  length,
  move,
  on,
  sub,
  unit,
} from "./buildings/geometry";
import { dressTown } from "./land";
import type { Point, Site, Street } from "./buildings";
import type { Reservation, Town, Work } from "./town";
import settlement from "../../rulesets/high-medieval-france/settlements.json";

type Stop = { along: string; offset: number; side: Street["side"] | "centre" };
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
    establishments?: {
      id: string;
      kind: string;
      structure?: string;
      parcel?: string;
      frontage?: { edge: number; bay: number };
    }[];
    parcels: {
      id: string;
      ring: Point[];
      use?: string;
      points?: { kind: string; at: Point }[];
      frontage?: {
        along: string;
        from: number;
        to: number;
        side: Street["side"] | "centre";
      }[];
    }[];
    "street-nodes": { id: string; at: Point }[];
    "street-segments": {
      id: string;
      from: string;
      to: string;
      width: number;
      via?: Point[];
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
function byId<T extends { id: string }>(items: T[]) {
  const map = new Map(items.map((i) => [i.id, i]));
  return (id: string) => {
    const item = map.get(id);
    if (!item) throw Error(`Unknown feature ${id}`);
    return item;
  };
}

type Road = Fixture["layers"]["street-segments"][number];

function pieces(road: Road, node: (id: string) => { at: Point }) {
  const line = [node(road.from).at, ...(road.via ?? []), node(road.to).at];
  let offset = 0;
  return line.slice(1).flatMap((end, i) => {
    const start = at(line, i),
      delta = sub(end, start),
      size = length(delta);
    if (!size) return [];
    const from = offset;
    offset += Math.round(size);
    return [
      {
        a: metres(start),
        b: metres(end),
        axis: unit(delta),
        size: size / 10,
        from,
        to: offset,
      },
    ];
  });
}
type Piece = ReturnType<typeof pieces>[number];

function projectLot(
  site: Site,
  structure: Structure,
  lot: Fixture["layers"]["parcels"][number],
  roads: (id: string) => Road,
  line: (id: string) => Piece[],
  neighbours: Structure[],
) {
  const { ring } = site,
    plot = lot.ring.map(metres);
  const streets: Street[] = [],
    shared: NonNullable<Site["shared"]> = [],
    projections: NonNullable<Site["projections"]> = [];
  site.streets = streets;
  site.shared = shared;
  site.projections = projections;
  const sides = ring.map((p, i) => {
    const d = edge(ring, i),
      axis = unit(d);
    return {
      p,
      axis,
      size: length(d),
      out: [axis[1], -axis[0]] as Point,
      edge: i,
    };
  });
  for (const other of neighbours) {
    if (other === structure) continue;
    for (const { p, axis, size, edge } of sides) {
      for (const [j, q] of other.footprint.entries()) {
        const a = sub(metres(q), p),
          b = sub(metres(at(other.footprint, j + 1)), p);
        if (Math.abs(cross(axis, a)) > 1e-6 || Math.abs(cross(axis, b)) > 1e-6)
          continue;
        const start = Math.max(0, dot(b, axis)),
          end = Math.min(size, dot(a, axis));
        if (end > start + 1e-6)
          shared.push({ edge, start, end, top: other.height / 100 });
      }
    }
  }
  // A rear dwelling may share the parcel's claim to a street. Split
  // candidate fronts at projected corners and keep the first wall hit.
  const obstacles = [
    ring,
    ...neighbours
      .filter((b) => b !== structure && b.parcel === lot.id)
      .map((b) => b.footprint.map(metres)),
  ];
  for (const span of lot.frontage ?? []) {
    const road = roads(span.along),
      width = road.width / 10;
    for (const [piece, r] of line(road.id).entries()) {
      const scale = r.size / (r.to - r.from);
      const lo = Math.max(0, (span.from - r.from) * scale),
        hi = Math.min(r.size, (span.to - r.from) * scale);
      if (hi <= lo) continue;
      for (const { p, edge, axis, size } of sides) {
        const sign = dot(axis, r.axis);
        if (Math.abs(sign) < 1e-7) continue;
        const side = sign > 0 ? "left" : "right";
        if (span.side !== "centre" && side !== span.side) continue;
        const offset = dot(sub(p, r.a), r.axis);
        const a = (lo - offset) / sign,
          b = (hi - offset) / sign;
        const start = Math.max(0, Math.min(a, b)),
          end = Math.min(size, Math.max(a, b));
        if (end - start < 1e-6) continue;
        const cuts = new Set([start, end]);
        for (const corner of obstacles.flat()) {
          const t = dot(sub(corner, p), r.axis) / sign;
          if (t > start + 1e-6 && t < end - 1e-6) cuts.add(t);
        }
        const sorted = [...cuts].sort((a, b) => a - b);
        for (const [index, end] of sorted.entries()) {
          if (!index) continue;
          const start = at(sorted, index - 1);
          const mid = move(p, axis, (start + end) / 2);
          if (
            shared.some(
              (w) =>
                w.edge === edge &&
                w.start < (start + end) / 2 &&
                w.end > (start + end) / 2,
            )
          )
            continue;
          const normal = left(r.axis);
          const distance =
            dot(sub(mid, r.a), normal) * Math.sign(sign) - width / 2;
          if (distance < -1e-6) continue;
          if (distance > 1e-6) {
            const ray = move([0, 0], normal, -Math.sign(sign));
            const blocked = obstacles.some((points) =>
              points.some((q, i) => {
                const delta = sub(at(points, i + 1), q),
                  den = cross(ray, delta);
                if (Math.abs(den) < 1e-7) return false;
                const v = sub(q, mid),
                  t = cross(v, delta) / den,
                  u = cross(v, ray) / den;
                return t > 1e-6 && t <= distance + 1e-6 && u >= 0 && u <= 1;
              }),
            );
            if (blocked || !inside(plot, move(mid, ray, distance - 1e-6)))
              continue;
          }
          const near = Math.max(0, distance) / Math.abs(sign);
          const margins: Point = [near, near + width / Math.abs(sign)];
          const prior = streets.at(-1);
          if (
            prior &&
            prior.segment === road.id &&
            prior.piece === piece &&
            prior.edge === edge &&
            prior.end === start &&
            Math.abs(prior.margins[0] - near) < 1e-6
          )
            prior.end = end;
          else
            streets.push({
              edge,
              start,
              end,
              segment: road.id,
              side,
              piece,
              margins,
              paving: road.works?.includes("paving") ? margins : undefined,
            });
        }
      }
    }
  }
  site.entrances = (structure.entrances ?? []).map((stop) => {
    let best = Infinity,
      match: { street: number; distance: number } | undefined;
    for (const [i, s] of streets.entries()) {
      if (
        s.segment !== stop.along ||
        (stop.side !== "centre" && s.side !== stop.side)
      )
        continue;
      const r = at(line(s.segment), s.piece);
      if (stop.offset < r.from || stop.offset > r.to) continue;
      const [x, y] = move(
        r.a,
        r.axis,
        ((stop.offset - r.from) * r.size) / (r.to - r.from),
      );
      const centre: Point = [Math.round(x * 10) / 10, Math.round(y * 10) / 10];
      const origin = move(
        centre,
        left(r.axis),
        stop.side === "centre"
          ? 0
          : ((stop.side === "left" ? 1 : -1) * roads(s.segment).width) / 20,
      );
      const { p, axis } = at(sides, s.edge);
      const distance = Math.min(
        s.end,
        Math.max(s.start, dot(sub(origin, p), axis)),
      );
      if (
        shared.some(
          (w) => w.edge === s.edge && distance > w.start && distance < w.end,
        )
      )
        continue;
      const gap = length(sub(move(p, axis, distance), origin));
      if (
        gap < best ||
        (gap === best && match && s.edge < at(streets, match.street).edge)
      ) {
        best = gap;
        match = { street: i, distance };
      }
    }
    return {
      stop: { segment: stop.along, side: stop.side, offset: stop.offset / 10 },
      match,
    };
  });
  for (const { edge, start, end } of streets)
    projections.push({ edge, start, end, distance: [1.5, 1.5], above: 0 });
  const front = streets[site.entrances[0]?.match?.street ?? 0];
  const back = front && at(sides, front.edge).axis;
  for (const { p, axis, size, out, edge: i } of sides) {
    if (streets.some((s) => s.edge === i) || shared.some((s) => s.edge === i))
      continue;
    const span = { edge: i, start: 0, end: size };
    const clearance = (d: number) => {
      const origin = move(p, axis, d);
      let depth = Infinity;
      for (const [j, q] of plot.entries()) {
        const segment = edge(plot, j),
          den = cross(out, segment);
        if (Math.abs(den) < 1e-8) continue;
        const v = sub(q, origin),
          t = cross(v, out) / den,
          h = cross(v, segment) / den;
        if (t >= -1e-6 && t <= 1 + 1e-6 && h >= -1e-6)
          depth = Math.min(depth, Math.max(0, h));
      }
      return Number.isFinite(depth) ? depth : 0;
    };
    const distance: Point = [clearance(0), clearance(size)];
    if (back && dot(axis, back) < -0.99 && Math.min(...distance) > 1e-6) {
      site.courtFaces ??= [];
      site.courtFaces.push(span);
      const level = site.kind === "mill" ? -0.3 : 0;
      projections.push({ ...span, distance, above: level, ground: level });
    } else projections.push({ ...span, distance: [1.5, 1.5], above: 0 });
  }
}

function towerFrame(tower: Tower, walls: Wall[]) {
  const walks: Point[] = [];
  for (const {
    line: [a, b],
  } of walls) {
    if (!on(a, b, tower.at)) continue;
    for (const p of [a, b]) {
      const d = sub(p, tower.at);
      if (length(d)) walks.push(unit(d));
    }
  }
  const [a, b] = walks;
  if (!a || !b || walks.length !== 2)
    throw Error(`Expected two wall walks at ${tower.id}`);
  if (dot(a, b) < -0.99999) return { axis: b };
  if (Math.abs(dot(a, b)) > 1e-6)
    throw Error(`Unsupported tower angle at ${tower.id}`);
  return { axis: cross(a, b) < 0 ? a : b, part: "corner-tower" };
}

export function project({ city, layers, seeds, reservations }: Fixture): Town {
  const node = byId(layers["street-nodes"]),
    segment = byId(layers["street-segments"]),
    parcel = byId(layers.parcels);
  const lines = byId(
    layers["street-segments"].map((r) => ({
      id: r.id,
      pieces: pieces(r, node),
    })),
  );
  const line = (id: string) => lines(id).pieces;
  const member = new Map(
    reservations.flatMap((r) =>
      Object.values(r.members).map((m) => [m.id, m] as const),
    ),
  );
  const buildings = layers.structures.filter(
    (s) =>
      !member.has(s.id) && s.kind !== "cemetery" && s.kind !== "market-place",
  );
  function bounds(points: Point[]) {
    const x = points.map((p) => p[0]),
      y = points.map((p) => p[1]);
    return {
      west: Math.min(...x),
      east: Math.max(...x),
      south: Math.min(...y),
      north: Math.max(...y),
    };
  }
  const boxes = buildings.map((structure) => ({
    structure,
    ...bounds(structure.footprint),
  }));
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
    const lot = parcel(s.parcel);
    if (kind === "market-hall")
      cover(`${id}-paving`, "market-place", lot.ring.map(metres), 0.012);
    site.permitted = [form.storeys.least, form.storeys.most.value];
    const { west, east, south, north } = bounds(s.footprint);
    const neighbours = boxes
      .filter(
        (b) =>
          b.structure.parcel === s.parcel ||
          (b.east >= west &&
            b.west <= east &&
            b.north >= south &&
            b.south <= north),
      )
      .map((x) => x.structure);
    projectLot(site, s, lot, segment, line, neighbours);
    site.establishments = layers.establishments
      ?.filter((e) => e.structure === id)
      .map(({ id, kind, frontage }) => ({ id, kind, frontage }));
  }
  const joints = new Map<
    string,
    { point: Point; radius: number; paved: boolean; count: number }
  >();
  for (const road of layers["street-segments"]) {
    for (const [i, { a, b, size, axis }] of line(road.id).entries()) {
      const width = road.width / 10,
        h = width / 2;
      const id = i ? `${road.id}-${i}` : road.id;
      if (road.works?.includes("bridge")) {
        works.push({
          id,
          kind: "bridge",
          position: [...move(a, axis, size / 2), 0.02],
          axis,
          length: size,
          width,
        });
      } else {
        const paved = road.works?.includes("paving"),
          normal = left(axis);
        for (const point of [a, b]) {
          const key = point.join(",");
          const joint = joints.get(key) ?? {
            point,
            radius: h,
            paved: false,
            count: 0,
          };
          joint.radius = Math.max(joint.radius, h);
          joint.paved ||= !!paved;
          joint.count++;
          joints.set(key, joint);
        }
        cover(
          id,
          paved ? "paving" : "earth",
          [
            move(a, normal, -h),
            move(b, normal, -h),
            move(b, normal, h),
            move(a, normal, h),
          ],
          paved ? 0.02 : 0.01,
        );
      }
    }
  }
  for (const [id, { point, radius, paved, count }] of joints) {
    if (count < 2) continue;
    const ring = Array.from({ length: 16 }, (_, i) =>
      move(
        point,
        [Math.cos((i * Math.PI) / 8), Math.sin((i * Math.PI) / 8)],
        radius,
      ),
    );
    cover(
      `junction-${id}`,
      paved ? "paving" : "earth",
      ring,
      paved ? 0.02 : 0.01,
    );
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
  const walls = layers.fortifications.filter(
    (w): w is Wall => w.kind === "town-wall",
  );
  for (const w of layers.fortifications) {
    if (w.kind === "tower")
      works.push({
        id: w.id,
        kind: w.kind,
        position: [...metres(w.at), 0],
        ...towerFrame(w, walls),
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
  const town: Town = {
    city,
    ruleset: "high-medieval-france",
    sites,
    works,
    reservations,
  };
  dressTown(town, layers);
  return town;
}
