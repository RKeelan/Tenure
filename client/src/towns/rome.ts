import settlements from "../../../rulesets/imperial-rome/settlements.json";
import society from "../../../rulesets/imperial-rome/society.json";
import { bounds } from "../access";
import type { Point } from "../buildings";
import {
  fortificationBlocks,
  readCity,
  visualSeeds,
  waterBlocks,
} from "../city";
import type { Fixture } from "../project";

type Structure = Fixture["layers"]["structures"][number];

/** The depth, in decimetres, of the two ranges of a market hall or palaestra. */
const range = 60;
/** The least height, in centimetres, that leaves room for the roofs of their walks. */
const rangeHeight = 500;

/**
 * Fit a building of the forum or baths to the Roman tileset. The tileset draws
 * a market hall or a palaestra as a range along one side of an open court, and
 * all four kinds only where they stand clear of their neighbours.
 */
function arrange(s: Structure): Structure[] {
  const { x0, x1, y0, y1 } = bounds(s.footprint);
  const box = (x0: number, y0: number, x1: number, y1: number): Point[] => [
    [x0, y0],
    [x1, y0],
    [x1, y1],
    [x0, y1],
  ];
  switch (s.kind) {
    // Its width is the least that the tileset draws, so it is shortened to
    // leave room for the eaves behind. The columns leave no place for a door.
    case "portico":
      return [{ ...s, entrances: [], footprint: box(x0, y0, x1, y1 - 5) }];
    case "basilica":
      return [{ ...s, footprint: box(x0 + 1, y0, x1, y1) }];
    case "market-hall":
    case "palaestra": {
      const height = Math.max(s.height, rangeHeight);
      return [
        { ...s, height, footprint: box(x0 + 1, y1 - range, x1 - 1, y1) },
        {
          ...s,
          height,
          id: `${s.id}-rear`,
          footprint: box(x0 + 1, y0 + 1, x1 - 1, y0 + 1 + range),
          entrances: [],
        },
      ];
    }
    default:
      return [s];
  }
}

/** The small Roman reference town. */
export async function imperialRome(cities?: string): Promise<Fixture> {
  const city = "imperial-rome";
  const { fortifications, water, ...layers } = await readCity(city, cities);
  const structures = layers.structures.flatMap(arrange);
  return {
    city,
    ruleset: { id: "imperial-rome", settlements, society },
    seeds: visualSeeds(city, structures),
    reservations: [],
    layers: { ...layers, structures, fortifications: [], water: [] },
    blocks: [
      ...fortificationBlocks(fortifications),
      ...waterBlocks(water, layers),
    ],
    plain: [
      "basilica",
      "baths",
      "guild-hall",
      "latrine",
      "shrine",
      "temple",
      "town-hall",
      "warehouse",
    ],
    surfaces: { "market-place": "street", paving: "street" },
    undressed: true,
    views: {
      Town: [112, 0, 58, 124, 142, 153],
      Forum: [93, 2, 72, -2, 18, 33],
      "Main street": [60, 1.4, 52, -45, 0.35, 0],
      "North Street": [82, 2, 151.5, -19, 3, -5.5],
      "Forum Street": [142, 1.8, 52, -18, 2.4, 0],
    },
  };
}
