import type { Detail, Vector } from "./buildings";

export type Mode = Detail | "auto";
export type MarketDay = "ordinary" | "weekly" | "fair";
export interface Subject {
  market?: "weekly" | "fair";
  min: Vector;
  max: Vector;
  height: number;
}
export interface Span {
  start: number;
  end: number;
  subject: number;
  detail: Detail;
}

// Use distance to the envelope so a long hall or curtain is still detailed
// at the end nearest the eye. Keep a dead band around 40% of screen height.
export function selectDetail(
  subject: Subject,
  eye: Vector,
  fov: number,
  previous?: Detail,
): Detail {
  const delta = (i: 0 | 1 | 2) =>
    Math.max(0, subject.min[i] - eye[i], eye[i] - subject.max[i]);
  const screen =
    2 *
    Math.hypot(delta(0), delta(1), delta(2)) *
    Math.tan((fov * Math.PI) / 360);
  const threshold =
    previous === "near" ? 0.36 : previous === "middle" ? 0.44 : 0.4;
  return subject.height >= screen * threshold ? "near" : "middle";
}

// Only the index buffer changes during a pan. Triangles outside the
// switchable spans (ground and paving) are common to both drawings.
export function selectIndices(
  source: Uint16Array | Uint32Array,
  output: Uint16Array | Uint32Array,
  spans: Span[],
  levels: (Detail | undefined)[],
) {
  let cursor = 0,
    written = 0;
  const copy = (end: number) => {
    if (end > cursor) output.set(source.subarray(cursor, end), written);
    written += end - cursor;
  };
  for (const span of spans) {
    if (levels[span.subject] === span.detail) continue;
    copy(span.start);
    cursor = span.end;
  }
  copy(source.length);
  return written;
}
