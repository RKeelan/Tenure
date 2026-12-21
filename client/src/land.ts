import type { Point, Site, Vector } from "./buildings";
import {
  at,
  centre,
  edge,
  frame,
  left,
  length,
  move,
  rectangle,
  sub,
  unit,
} from "./buildings/geometry";
import type { Fixture } from "./project";
import { riverside } from "./terrain";
import type { Town } from "./town";

const east: Point = [1, 0];
const crops = ["vegetables", "beans", "herbs"];
const homes = new Set(["house", "small-house", "lodging-house"]);
const uses = new Set(["lane", "court", "green", "farmyard", "garden", "field"]);
const trades: Record<string, string> = {
  "block-1-1-1-building": "drapery",
  "block-1-1-2-building": "bakery",
  "block-1-1-3-building": "tavern",
  "block-1-1-11-building": "smithy",
  "block-1-1-12-building": "shoemaker-shop",
};

type Parcel = NonNullable<Town["parcels"]>[number];

export function dressTown(town: Town, layers: Fixture["layers"]) {
  const reference = town.city === "french-market-town";
  const structures = new Map(layers.structures.map((s) => [s.id, s.parcel]));
  const parcels: Parcel[] = layers.parcels.map((lot) => ({
    id: lot.id,
    ring: lot.ring.map(([x, y]): Point => [x / 10, y / 10]),
    structures: layers.structures
      .filter((s) => s.parcel === lot.id)
      .map((s) => s.id),
    use: lot.use ?? (reference && uses.has(lot.id) ? lot.id : ""),
    establishments:
      layers.establishments
        ?.filter((e) => e.parcel === lot.id)
        .map((e) => e.id) ?? [],
  }));
  town.parcels = parcels;
  const lots = new Map(parcels.map((p) => [p.id, p]));
  const wells = town.works.flatMap((w) =>
    w.kind === "well" && "position" in w
      ? [[w.position[0], w.position[1]] as Point]
      : [],
  );
  function place(
    part: string,
    point: Point,
    axis: Point = east,
    scale?: Vector,
    height = 0,
    market?: "weekly" | "fair",
  ) {
    town.works.push({
      id: `${part}-${town.works.length}`,
      kind: "decoration",
      part,
      position: [...point, height],
      axis,
      scale,
      market,
    });
  }
  function patch(kind: string, ring: Point[], height: number) {
    town.works.push({ id: `${kind}-${town.works.length}`, kind, ring, height });
  }
  function strip(a: Point, b: Point, width: number, height: number) {
    const n = left(unit(sub(b, a)));
    patch(
      "earth",
      [
        move(a, n, -width / 2),
        move(b, n, -width / 2),
        move(b, n, width / 2),
        move(a, n, width / 2),
      ],
      height,
    );
  }
  for (const lot of layers.parcels) {
    for (const {
      kind,
      at: [x, y],
    } of lot.points ?? [])
      place(kind, [x / 10, y / 10]);
  }
  for (const lot of parcels) {
    if (!uses.has(lot.use)) continue;
    const grass =
      lot.use === "green" || lot.use === "garden" || lot.use === "field";
    patch(
      grass ? "ground" : lot.use === "court" ? "paving" : "earth",
      lot.ring,
      -0.01,
    );
    if (!rectangle(lot.ring)) continue;
    const box = frame(lot.ring, unit(edge(lot.ring, 0)));
    const { point, along: w, across: d, x } = box;
    if (lot.use === "garden") {
      strip(point(w / 2, 0), point(w / 2, d - 1), 1.5, 0);
      for (let i = 2; i < w - 1; i += 3) {
        if (Math.abs(i - w / 2) < 1.8) continue;
        for (let j = 3; j < d * 0.55 - 1.5; j += 3.6)
          place(at(crops, Math.round(i + j)), point(i, j), x);
      }
      for (let i = 3; i < w - 2; i += 5)
        for (let j = d * 0.55 + 3; j < d - 2; j += 5)
          if (Math.abs(i - w / 2) > 2) place("fruit-tree", point(i, j), x);
    }
    if (lot.use === "field")
      place("field-winter", centre(lot.ring), x, [w / 12, 1, d / 36]);
    if (lot.use === "farmyard" && d >= 14 && w >= 4) {
      place("hay-cart", point(w / 2, 5), x);
      place("trough", point(w / 2, d - 2), x);
      place("horse", point(w / 2, d - 5), x);
    }
    if (lot.use === "green" && w >= 3)
      for (let j = 3; j < d - 2; j += 7) place("sapling", point(w / 2, j), x);
  }
  if (!reference) return;
  riverside(town);
  place("abutment", [172, -34], [0, 1], undefined, 0.02);
  place("abutment", [172, -90], [0, -1], undefined, 0.02);
  place("bank-stair", [166, -38], [0, 1], [0.56, 5.8 / 4.5, 1], -5.8);
  strip([166, -33.5], [166, -20], 1.8, 0);
  strip([166, -20], [169.3, -20], 1.8, 0);
  for (const w of town.works.slice()) {
    if (
      w.kind !== "town-wall" ||
      !("position" in w) ||
      !w.length ||
      w.length < 35
    )
      continue;
    const [x, y] = w.position;
    const start = move(move([x, y], w.axis, 13), left(w.axis), 1.8);
    place("walk-stair", start, w.axis);
  }
  for (const x of [28, 57, 90, 115, 145, 244, 263, 278, 303, 315, 355]) {
    place("willow", [x, -26], east, [1, 1 + (x % 5) * 0.06, 1]);
    const bend = x < 145 || x > 236 ? 9 * Math.sin(x / 70) : 0;
    place(
      "reeds",
      [x, -38.5 + bend * 0.6],
      east,
      undefined,
      x < 188 ? -5.95 : -6.55,
    );
  }
  for (const x of [-80, -34, 24, 65, 99, 137, 209, 255, 310, 350, 380, 415]) {
    for (const y of [289, -158]) {
      const kinds = ["pasture", "winter", "spring", "fallow", "tilled", "hay"];
      place(`field-${at(kinds, x + y)}`, [x, y], east, [2.15, 1, 1.86]);
    }
  }
  for (const x of [-62, 420])
    for (let i = 0; i < 10; i++) {
      const y = 12 + 23 * i;
      place(
        `field-${at(["winter", "spring", "hay", "pasture", "fallow"], i + x)}`,
        [x, y],
        [0, 1],
        [1.76, 1, 1.95],
      );
      if (i % 3 === 0)
        for (let j = 0; j < 4; j++) place("scrub", [x - 33 + j * 4, y + 11]);
    }
  for (const y of [-171, 318]) place("track", [172, y], [0, 1], [22, 1, 1]);
  const sides = new Map<string, { a: Point; b: Point }>();
  function fence(a: Point, b: Point, kind: string) {
    const d = sub(b, a),
      n = Math.ceil(length(d) / 2);
    for (let i = 0; i < n; i++)
      place(kind, move(a, d, (i + 0.5) / n), unit(d), [
        length(d) / (2 * n),
        1,
        1,
      ]);
    place("end-post", b);
  }
  function yard(site: Site, lot: Parcel) {
    const face = site.courtFaces?.[0];
    if (!face || !rectangle(site.ring) || !rectangle(lot.ring)) return;
    const axis = unit(edge(site.ring, face.edge));
    const box = frame(lot.ring, axis);
    const width = box.along,
      depth = box.v(at(site.ring, face.edge));
    if (depth < 4 || width < 4 || Math.abs(width - face.end) > 0.01) return;
    // In this frame the rear lane is at zero, and the door at depth.
    const point = box.point,
      mid = width / 2;
    const shared = wells.some(
      (p) =>
        box.u(p) > -3.5 && box.u(p) < width + 3.5 && Math.abs(box.v(p)) < 3.5,
    );
    if (!lot.use) lot.use = shared ? "well court" : "yard";
    lot.access = [point(mid, depth), point(mid, 0)];
    const path = shared ? 3 : 1;
    strip(point(0, path / 2), point(width, path / 2), path, -0.006);
    strip(point(mid, path), point(mid, depth), 1.14, 0.004);
    if (!shared) {
      const boundary = site.seed % 3 ? "fence" : "hurdle";
      fence(point(0, 1), point(mid - 0.76, 1), boundary);
      fence(point(mid + 0.76, 1), point(width, 1), boundary);
      place("gate-foot", point(mid, 1), [-axis[0], -axis[1]]);
    }
    for (const x of [0, width]) {
      const start = point(x, 0),
        key = `${start.map((v) => v.toFixed(3)).join(",")}/${axis.join(",")}`;
      const a = point(x, path),
        b = point(x, depth);
      const prior = sides.get(key);
      if (!prior || length(sub(prior.b, prior.a)) > depth - path)
        sides.set(key, { a, b });
    }
    if (shared) return;
    if (width >= 5.7 && depth >= 6) {
      place(at(crops, site.seed), point(1.32, depth - 2.5), axis);
      const item = site.seed % 7;
      const smith = site.establishments?.some((e) => e.kind === "smithy");
      if ((smith || item === 4) && width >= 6.25 && depth >= 6.4) {
        // Turn the open side towards the central path.
        place(
          smith ? "workshop" : "woodshed",
          point(width - 1.38, depth - 2.35),
          [axis[1], -axis[0]],
        );
      } else if (item === 5)
        place("laundry", point(width - 1.4, depth - 2.1), left(axis));
      else if (item !== 0)
        place(
          item === 1 ? "water-tub" : item === 2 ? "chopping-block" : "hen",
          point(width - 1.2, depth - 1.65),
          axis,
        );
      if (depth >= 15) {
        place("sapling", point(width - 1.3, depth - 5), axis);
        place(at(crops, site.seed + 1), point(1.32, depth - 6), axis);
        place("fruit-tree", point(1.42, depth - 10), axis, [0.68, 0.8, 0.68]);
        place("privy", point(1, 2.1), [-axis[0], -axis[1]]);
      }
    }
  }
  for (const site of town.sites) {
    const lot = lots.get(structures.get(site.id) ?? "");
    if (!lot || !homes.has(site.kind)) continue;
    const trade = trades[site.id];
    if (!layers.establishments && trade)
      site.establishments = [{ id: `sample-${site.id}`, kind: trade }];
    yard(site, lot);
  }
  for (const { a, b } of sides.values()) fence(a, b, "fence");
  for (const well of wells) place("well-apron", well, east, undefined, 0.014);
  const burial = lots.get("burial-ground");
  if (burial) {
    burial.use = "cemetery";
    place("cemetery-yard", centre(burial.ring), [-1, 0], undefined, 0.013);
    strip([137, 158], [142, 158], 1.8, 0.005);
    strip([142, 158], [142, 151], 1.8, 0.005);
  }
  const goods = ["grain", "bakery", "butchery", "drapery"];
  for (const x of [178, 182, 190, 194, 199.3, 212.7, 218, 222, 232, 236]) {
    const outside = x < 197 || x > 215;
    for (let i = 0; i < 7; i++) {
      const p: Point = [x, 89.3 + (i * 32) / 7];
      if (wells.some((w) => length(sub(w, p)) < 5)) continue;
      const facing: Point = x < 206 ? [0, 1] : [0, -1];
      const market = [178, 194, 218, 236].includes(x) ? "fair" : "weekly";
      place(
        `table-${at(goods, Math.floor(x) + i)}`,
        p,
        facing,
        undefined,
        0.013,
        market,
      );
      if (outside) place("awning", p, facing, undefined, 0.013, market);
    }
  }
}
