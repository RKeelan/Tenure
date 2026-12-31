/** Geometry uses east, north and elevation in metres. */
export type Point = [number, number];
export type Vector = [number, number, number];
export type Dimension = number | Point;
export type Detail = "near" | "middle";
export type Reduction = "facets" | "reveals" | "bands" | "flat-parts";
export type Edge = "principal" | "open" | "street" | "court" | "shared";
export type Level = number | "upper";
export type Limits = Record<Detail | "materials", number>;

export interface Interval {
  edge: number;
  start: number;
  end: number;
}
export interface Street extends Interval {
  segment: string;
  side: "left" | "right";
  piece: number;
  margins: Point;
  paving?: Point;
}
export interface Entrance {
  stop: { segment: string; side: Street["side"] | "centre"; offset: number };
  /** Index into streets and absolute distance on its original edge. Absent on a failed match. */
  match?: { street: number; distance: number };
}
export interface Site {
  id: string;
  kind: string;
  seed: number;
  ring: Point[];
  floor: number;
  height: number;
  /** Elevation at each vertex, defaulting to floor. */
  terrain?: number[];
  /** The roof material, or an empty string for a structure without a roof. */
  roof: string;
  wall: string;
  storeys?: number;
  permitted?: Point;
  /** The band of wealth it was built for, which weights its grades and finishes. It never changes. */
  wealthBand?: string;
  streets?: Street[];
  entrances?: Entrance[];
  shared?: (Interval & { top?: number })[];
  courts?: Point[][];
  /** Required ground-floor door on a court face, in world coordinates. */
  courtDoor?: Point;
  /** Allow ordinary court doors in a plan that courtDoor doesn't fit. The plan is then marked courtDoorOmitted. */
  courtDoorOptional?: boolean;
  /** Walls facing a court. One marked doorOnly has doors and windows but no other parts. */
  courtFaces?: (Interval & { doorOnly?: boolean })[];
  /** Authorised outward distances at both ends, interpolated along the interval. */
  projections?: (Interval & {
    distance: Point;
    above: number;
    ground?: number;
  })[];
  stage?: "unstarted" | "construction" | "standing" | "ruin" | "removed";
  vacant?: boolean;
  derelict?: boolean;
  fire?: boolean;
  establishments?: {
    id: string;
    kind: string;
    frontage?: { edge: number; bay: number };
  }[];
}

export interface When {
  shape?: "rectangle" | "convex-quad" | "convex" | "concave";
  party?: "any" | "none";
  width?: Point;
  length?: Point;
  depth?: Point;
  front?: Point;
  height?: Point;
  storeys?: Point;
  roof?: string[];
  wall?: string[];
}
export interface Storey {
  height: Dimension;
  surface: string;
  support: "posts" | "frame" | "wall";
  repeat?: boolean;
  pattern?: { surface: string; base: number; cells: number[] };
  jetty?: {
    edge: "principal" | "street";
    mode: "along-sides" | "perpendicular";
    distance: Dimension;
  };
}
export interface Roof {
  family: "flat" | "lean-to" | "inward" | "gable" | "hip";
  ridge?: "long" | "short" | "front";
  pitch?: Dimension;
  surface: string;
  maximumRise?: number;
  thickness?: number;
  /** Surface of the underside, by default that of the roof. */
  soffit?: string;
  overhang?: number;
  /** Boards on overhanging sides, on both gables and eaves unless `at` is given. */
  edge?: { surface: string; at?: "gable" | "eave"; drop?: number };
  hipChance?: number;
  hipFraction?: number;
  opening?: Point;
  band?: string;
}
export interface Gallery {
  depth: number;
  support: "joists" | "piers";
  clearance: number;
  inset: number;
  margin: number;
  surface: string;
  door?: string;
  choices: {
    weight: number;
    form: "open" | "enclosed" | "partial";
    fraction?: number;
    position?: "left" | "centre" | "right";
  }[];
}
export interface Row {
  edge: Edge;
  storey: Level;
  reserve?: { at: "entrance"; width: number; part: string };
  spacing: Dimension;
  minimumCount?: number;
  minimumWidth?: number;
  pier: number;
  margin?: number;
  clearance?: number;
  align?: "below" | "pairs";
  sill: number;
  head: number;
  shape: "flat" | "round" | "segmental" | "pointed";
  part: string;
  surround?: string;
  shop?: boolean;
  reveal?: {
    depth: number;
    lining: Vector;
    backing: "separate" | "face";
    panes: boolean;
  };
  gallery?: Gallery;
}
export interface Placement {
  at:
    | "edge"
    | "bay"
    | "bay-boundary"
    | "opening"
    | "storey"
    | "eave"
    | "ridge"
    | "ground"
    | "roof"
    | "shop";
  part: string;
  edge?: Edge;
  storey?: Level;
  offset?: Vector;
  spacing?: number;
}
export interface Rule {
  when?: When;
  layout: "single" | "ranges" | "hall";
  ranges?: {
    rearStoreys: number;
    rearHeight?: Dimension;
    rearRoof?: Roof;
    split?: {
      minimumDepth: number;
      fraction: Dimension;
      front: Point;
      minimumRear: number;
    };
  };
  storeys: Storey[];
  bays?: { axis: "long"; spacing: Dimension; maximum: number; aisle?: number };
  roof: Roof;
  rows?: Row[];
  placements?: Placement[];
  fittings?: Record<string, Placement[]>;
  /** Finishes in the library, one of which each structure takes. */
  finishes?: {
    finish: string;
    weight?: number;
    /** Weights by wealth band, each in place of `weight`. */
    weights?: Record<string, number>;
    wall?: string[];
    roof?: string[];
  }[];
  states?: {
    vacant?: Record<string, string>;
    derelict?: Record<string, string>;
    fire?: Placement[];
  };
  reductions?: Reduction[];
  limits?: Partial<Limits>;
}
/** A rule as a package gives it, whose rows can include the names of lists in the library. */
export type NamedRule = Omit<Rule, "rows"> & { rows?: (string | Row)[] };
/** Replacements for the surfaces and parts that a plan names. */
export interface Finish {
  surfaces?: Record<string, string>;
  parts?: Record<string, string>;
}
/** A town's percentages of the plans' weights for finishes, 100 for a name that is absent. */
export type Factors = Record<string, number>;
export interface GradedRule<R = Rule> {
  when?: When;
  grades: { weight: number; plan: R }[];
  weights?: Record<string, number[]>;
}
export interface Mesh {
  path: string;
  triangles: number;
  bindings: Record<string, string>;
  colourScale: number;
  attributes: ("skyVis" | "band" | "opening" | "lining")[];
}
export interface Sprite {
  surface: string;
  region: string;
  size: Point;
  pivot: Point;
}
export interface Part {
  size: Vector;
  stretch: ("x" | "y" | "z")[];
  clearance: [Vector, Vector];
  near: Mesh | Sprite;
  middle: Mesh | Sprite;
}
export interface Surface {
  repeat?: Point;
  baseColour?: { width: number; height: number };
  regions?: Record<string, { origin: Point; size: Point; repeat?: Point }>;
}
/** The building subset of a validated format 1 package. */
export interface Catalogue<R = NamedRule> {
  buildings: Record<string, (R | GradedRule<R>)[]>;
  library?: {
    rows?: Record<string, Row[]>;
    finishes?: Record<string, Finish>;
  };
  parts: Record<string, Part>;
  materials: {
    roof: Record<string, string>;
    wall: Record<string, string>;
    surfaces: Record<string, Surface>;
  };
  fallback: { roof: string; wall: string; ground: string };
  limits: Limits;
}
