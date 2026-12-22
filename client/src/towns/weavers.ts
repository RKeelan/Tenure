import type { Fixture } from "../project";

// Two cottages share an irregular court. A passage along the east gable
// opens onto the street, with a branch to the well on the west side.
export const weavers: Fixture = {
  city: "weavers-end",
  reservations: [],
  seeds: { loom: 23, dyer: 41 },
  views: {
    "Weavers' End": [-10, 1, 10, 10, 28, 22],
    "Side passage": [-13, 0, 13, 6, 29, -9],
    "Well court": [-13, 1.5, 15, 4, 9, -13],
  },
  layers: {
    "street-nodes": [
      { id: "west", at: [-300, 0] },
      { id: "east", at: [100, 0] },
    ],
    "street-segments": [{ id: "way", from: "west", to: "east", width: 60 }],
    fortifications: [],
    water: [{ id: "spring", kind: "well", at: [-190, 190] }],
    parcels: [
      {
        id: "close",
        use: "court",
        ring: [
          [-230, 30],
          [-30, 30],
          [-30, 160],
          [-60, 160],
          [-60, 220],
          [-210, 240],
          [-230, 210],
        ],
        frontage: [{ along: "way", side: "left", from: 70, to: 270 }],
        routes: [
          {
            structure: "loom",
            path: [
              [-160, 130],
              [-160, 190],
              [-170, 190],
            ],
            well: "spring",
          },
          {
            structure: "dyer",
            path: [
              [-90, 130],
              [-90, 145],
              [-45, 145],
              [-45, 30],
            ],
            gate: true,
          },
          {
            structure: "loom",
            path: [
              [-160, 130],
              [-160, 145],
              [-90, 145],
              [-45, 145],
              [-45, 30],
            ],
            gate: true,
          },
        ],
        fences: [
          [
            [-60, 30],
            [-30, 30],
          ],
          [
            [-30, 30],
            [-30, 160],
          ],
          [
            [-30, 160],
            [-60, 160],
          ],
          [
            [-60, 160],
            [-60, 220],
          ],
          [
            [-60, 220],
            [-210, 240],
          ],
        ],
        points: [
          { kind: "herbs", at: [-110, 185] },
          { kind: "sapling", at: [-85, 190] },
        ],
      },
    ],
    structures: [
      {
        id: "loom",
        kind: "house",
        parcel: "close",
        height: 920,
        footprint: [
          [-210, 30],
          [-140, 30],
          [-140, 130],
          [-210, 130],
        ],
        entrances: [{ along: "way", offset: 110, side: "left" }],
      },
      {
        id: "dyer",
        kind: "house",
        parcel: "close",
        height: 920,
        footprint: [
          [-140, 30],
          [-60, 30],
          [-60, 130],
          [-140, 130],
        ],
        entrances: [{ along: "way", offset: 195, side: "left" }],
      },
    ],
  },
};
