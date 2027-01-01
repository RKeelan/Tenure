/** What the recorders draw at random. */
import type { Point } from "./buildings";
import { draw, left, move, unit } from "./buildings/geometry";

export const count = (n: number) => Array.from({ length: n }, (_, i) => i);
/** A repeatable number from 0 up to 1. */
export const chance = (seed: number, purpose: string, i = 0) =>
  draw(seed, purpose, i);
/** One of a list, which can have `undefined` in it. */
export const pick = <T>(seed: number, purpose: string, list: T[], i = 0): T =>
  list[Math.floor(chance(seed, purpose, i) * list.length)] as T;
/** A whole number of steps from one number up to another. */
export const between = (
  seed: number,
  purpose: string,
  low: number,
  high: number,
  step = 0.25,
) => low + step * Math.floor((chance(seed, purpose) * (high - low)) / step);

/** Directions to turn everything to. The first two leave whole numbers whole. */
export const turns: Point[] = [[1, 0], [0, 1], [0.6, 0.8], unit([5, -2])];
/** Turn and move a point, or a direction if it isn't moved. */
export const turned =
  (axis: Point, by: Point = [0, 0]) =>
  ([x, y]: Point): Point =>
    move(move(by, axis, x), left(axis), y);
