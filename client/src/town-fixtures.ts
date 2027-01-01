/** Surveys shared by the town tests and the recordings of project. */
import type { Point } from "./buildings";
import { at, length, sub } from "./buildings/geometry";
import type { Fixture } from "./project";

export function fixture(): Fixture {
  return {
    city: "town",
    reservations: [],
    seeds: { a: 37, b: 65 },
    layers: {
      "street-nodes": [
        { id: "west", at: [0, 0] },
        { id: "east", at: [200, 0] },
      ],
      "street-segments": [
        { id: "road", from: "west", to: "east", width: 60, works: ["paving"] },
      ],
      parcels: [
        {
          id: "left",
          ring: [
            [0, -210],
            [60, -210],
            [60, -30],
            [0, -30],
          ],
          frontage: [{ along: "road", side: "right", from: 0, to: 60 }],
        },
        {
          id: "right",
          ring: [
            [60, -210],
            [140, -210],
            [140, -30],
            [60, -30],
          ],
          frontage: [{ along: "road", side: "right", from: 60, to: 140 }],
        },
      ],
      structures: [
        {
          id: "a",
          parcel: "left",
          kind: "house",
          height: 920,
          footprint: [
            [0, -150],
            [60, -150],
            [60, -30],
            [0, -30],
          ],
          entrances: [{ along: "road", side: "right", offset: 20 }],
        },
        {
          id: "b",
          parcel: "right",
          kind: "house",
          height: 1150,
          footprint: [
            [60, -130],
            [140, -130],
            [140, -30],
            [60, -30],
          ],
        },
      ],
      fortifications: [
        {
          kind: "town-wall",
          id: "wall",
          width: 24,
          line: [
            [0, 300],
            [500, 300],
          ],
        },
        {
          kind: "gate",
          id: "gate",
          on: { along: "wall", offset: 200, side: "centre" },
        },
      ],
      water: [],
    },
  };
}

/**
 * A row of houses with yards on both sides of a street, in decimetres. The
 * street starts at an angle and can curve to the left. Fronts stand `off`
 * from its edges, and every corner is rounded.
 */
export function row(angle: number, radius = Infinity, off = 0) {
  const f = fixture();
  const width = 60,
    count = 4;
  const place = (along: number, across: number): Point => {
    const bend = along / radius;
    const [x, y]: Point = bend
      ? [
          (radius - across) * Math.sin(bend),
          radius - (radius - across) * Math.cos(bend),
        ]
      : [along, across];
    return [
      Math.round(x * Math.cos(angle) - y * Math.sin(angle)),
      Math.round(x * Math.sin(angle) + y * Math.cos(angle)),
    ];
  };
  const line = Array.from({ length: 13 }, (_, i) => place(i * 35, 0));
  const measured = [0];
  for (const [i, p] of line.slice(1).entries())
    measured.push(at(measured, i) + Math.round(length(sub(p, at(line, i)))));
  const offset = (along: number) => {
    const i = Math.floor(along / 35);
    const [a, b] = [at(measured, i), at(measured, i + 1)];
    return Math.round(a + (b - a) * (along / 35 - i));
  };
  const { layers } = f;
  layers.fortifications = [];
  layers["street-nodes"] = [
    { id: "west", at: at(line, 0) },
    { id: "east", at: at(line, -1) },
  ];
  layers["street-segments"] = [
    { id: "road", from: "west", to: "east", width, via: line.slice(1, -1) },
  ];
  layers.parcels = [];
  layers.structures = [];
  f.seeds = {};
  for (const side of ["left", "right"] as const)
    for (let i = 0; i < count; i++) {
      const from = 20 + i * 80,
        to = from + 80;
      const box = (depth: number) => {
        const near = width / 2 + off;
        const ring = [
          [from, near],
          [to, near],
          [to, near + depth],
          [from, near + depth],
        ] as Point[];
        return side === "left"
          ? ring.map(([u, v]) => place(u, v))
          : ring.map(([u, v]) => place(u, -v)).reverse();
      };
      const id = `${side}-${i}`;
      f.seeds[id] = 37 + 5 * i;
      layers.parcels.push({
        id: `${id}-lot`,
        ring: box(260),
        frontage: [{ along: "road", side, from: offset(from), to: offset(to) }],
      });
      layers.structures.push({
        id,
        parcel: `${id}-lot`,
        kind: "house",
        height: 920,
        footprint: box(90 + 10 * (i % 3)),
        entrances: [{ along: "road", side, offset: offset(from + 40) }],
      });
    }
  return f;
}

export const box = (x: number, y: number, u: number, v: number): Point[] => [
  [x, y],
  [u, y],
  [u, v],
  [x, v],
];

/**
 * A town of lots along the axes, with a corner lot on each side of a crossing,
 * a sharp corner, the head of a street, and lots that are narrow, shallow, set
 * back, or wider than their houses.
 */
export function straightTown() {
  const f = fixture();
  const { layers } = f;
  layers.fortifications = [];
  layers["street-nodes"] = Object.entries({
    west: [0, 0],
    crossing: [400, 0],
    sharp: [1200, 0],
    east: [1400, 0],
    north: [400, 600],
    head: [900, 310],
    close: [900, 500],
    slant: [900, -400],
  }).map(([id, p]) => ({ id, at: p as Point }));
  layers["street-segments"] = [
    { id: "road-1", from: "west", to: "crossing", width: 60 },
    { id: "road-2", from: "crossing", to: "sharp", width: 60 },
    { id: "road-3", from: "sharp", to: "east", width: 60 },
    { id: "cross", from: "crossing", to: "north", width: 40 },
    { id: "close", from: "close", to: "head", width: 60 },
    { id: "slant", from: "sharp", to: "slant", width: 40 },
  ];
  layers.parcels = [];
  layers.structures = [];
  f.seeds = {};
  type Claims = NonNullable<Fixture["layers"]["parcels"][number]["frontage"]>;
  const add = (
    id: string,
    ring: Point[],
    footprint: Point[],
    frontage: Claims,
    door = 0.5,
    claim = at(frontage, 0),
  ) => {
    f.seeds[id] = 37 + 5 * layers.structures.length;
    layers.parcels.push({ id: `${id}-lot`, ring, frontage });
    layers.structures.push({
      id,
      parcel: `${id}-lot`,
      kind: "house",
      height: 920,
      footprint,
      entrances: [
        {
          along: claim.along,
          side: claim.side,
          offset: Math.round(claim.from + door * (claim.to - claim.from)),
        },
      ],
    });
  };
  const lot = (
    id: string,
    [x, u]: Point,
    { deep = 260, house = 100, wide = u - x, back = 0, yard = 0 } = {},
    others: Claims = [],
  ) => {
    const [road, base] = x < 400 ? ["road-1", 0] : ["road-2", 400];
    const front = 30 + yard;
    add(
      id,
      box(x, front, u, front + deep),
      box(x, front + back, x + wide, front + back + house),
      [
        { along: road, side: "left", from: x - base, to: u - base },
        ...others,
      ] as Claims,
    );
  };
  lot("plain", [0, 80]);
  lot("narrow", [80, 130]);
  lot("passage", [130, 210], { wide: 60, house: 110 });
  lot("shallow", [210, 290], { deep: 150 });
  lot("corner", [290, 380], {}, [
    { along: "cross", side: "left", from: 30, to: 290 },
  ]);
  lot("far-corner", [420, 500], { house: 90 }, [
    { along: "cross", side: "right", from: 30, to: 290 },
  ]);
  lot("apart", [500, 570], { wide: 69 });
  lot("strip", [570, 650], { deep: 101 });
  lot("short", [650, 740], { yard: 10 });
  lot("forecourt", [740, 820], { back: 30 });
  add("head", box(860, 100, 940, 320), box(860, 220, 940, 320), [
    { along: "close", side: "centre", from: 165, to: 190 },
  ]);
  // The street that the door is not on comes first.
  const claims: Claims = [
    { along: "slant", side: "right", from: 20, to: 250 },
    { along: "road-2", side: "right", from: 600, to: 752 },
  ];
  add(
    "sharp",
    [
      [1000, -188],
      [1034, -188],
      [1152, -30],
      [1000, -30],
    ],
    [
      [1000, -130],
      [1077, -130],
      [1152, -30],
      [1000, -30],
    ],
    claims,
    0.9,
    at(claims, 1),
  );
  return f;
}
