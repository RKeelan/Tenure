/** What the recordings of `drawTown` have of a town. Lists stand for the fields of a Rust type. */
import { digest } from "./buildings/record-json";
import type { Subject } from "./detail";
import type { Drawn, Faces, Placement } from "./geometry";

/** A buffer in 64 bits, or as the client gives it to the graphics card */
const buffer = (b: Faces, narrow?: boolean) => [
  ...[b.position, b.normal, b.uv, b.colour, b.band, b.opening, b.lining].map(
    (list = []) => Array.from(narrow ? new Float32Array(list) : list),
  ),
  Array.from(b.index),
  (b.spans ?? []).map((s) => [s.start, s.end, s.subject, s.detail]),
];
const placement = ({ part, mesh, selection, reveal }: Placement) => [
  part.position,
  part.axis,
  part.scale,
  part.opening && [part.opening.width, part.opening.head - part.opening.sill],
  reveal && [reveal.depth, reveal.lining],
  mesh.path,
  mesh.triangles,
  Object.entries(mesh.bindings),
  mesh.colourScale,
  mesh.attributes,
  selection && [selection.subject, selection.detail],
];
const subject = (s: Subject) => [s.min, s.max, s.height, s.market];

/** The counts and the hashes that the recordings have of a drawing */
export function drawing({ buffers, instances, failures, subjects }: Drawn) {
  const placed = instances.map(placement);
  const seen = subjects.map(subject);
  return {
    buffers: Array.from(buffers, ([surface, b]) => ({
      surface,
      corners: b.position.length / 3,
      hash: digest(buffer(b)),
      narrow: digest(buffer(b, true)),
    })),
    placements: [placed.length, digest(placed)],
    failures,
    subjects: [seen.length, digest(seen)],
  };
}
/** A drawing in full */
export const whole = ({ buffers, instances, subjects }: Drawn) => [
  Array.from(buffers.values(), (b) => buffer(b)),
  instances.map(placement),
  subjects.map(subject),
];
