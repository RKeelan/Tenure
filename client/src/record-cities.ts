/** The example towns before their lots are laid out. */
import type { Fixture } from "./project";
import { frenchTown } from "./towns/french";
import { imperialRome } from "./towns/rome";
import { weavers } from "./towns/weavers";

export async function examples() {
  // The decorations and river do not need the rest of the French town or its landmark models.
  const source: Fixture = {
    city: "market",
    reservations: [],
    seeds: {},
    layers: {
      structures: [
        "mill",
        "block-1-1-1-building",
        "block-1-1-2-building",
        "block-1-1-3-building",
        "block-1-1-11-building",
        "block-1-1-12-building",
      ].map((id) => ({
        id,
        parcel: "court",
        kind: "house",
        height: 550,
        footprint: [
          [0, 0],
          [90, 0],
          [90, 80],
          [0, 80],
        ],
      })),
      parcels: [
        {
          id: "burial-ground",
          ring: [
            [1290, 1510],
            [1340, 1510],
            [1350, 1610],
            [1290, 1630],
          ],
        },
        {
          id: "court",
          ring: [
            [0, 0],
            [90, 0],
            [90, 80],
            [0, 80],
          ],
        },
        {
          id: "garden",
          use: "yard",
          ring: [
            [0, 0],
            [90, 0],
            [90, 80],
            [0, 80],
          ],
        },
      ],
      "street-nodes": [],
      "street-segments": [
        { id: "mill-lane", from: "west", to: "east", width: 60 },
      ],
      water: [{ id: "spring", kind: "well", at: [1820, 915] }],
      fortifications: [],
    },
  };
  const rome = await imperialRome("../cities");
  // Rules are read directly from the same checked-in files by the crate.
  return {
    source,
    french: frenchTown(source),
    rome: { ...rome, ruleset: undefined },
    weavers,
  };
}
