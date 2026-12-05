import { expect, test } from "bun:test";
import { createView } from "./scene.ts";

test("createView sets the camera's aspect ratio", () => {
  const { camera } = createView(16 / 9);
  expect(camera.aspect).toBeCloseTo(16 / 9);
});
