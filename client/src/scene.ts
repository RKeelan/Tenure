import { Color, PerspectiveCamera, Scene } from "three";

export interface View {
  scene: Scene;
  camera: PerspectiveCamera;
}

/** Creates the scene and the camera that looks at it, for a viewport of the given aspect ratio. */
export function createView(aspect: number): View {
  const scene = new Scene();
  scene.background = new Color(0x87ceeb);
  const camera = new PerspectiveCamera(50, aspect, 0.1, 10_000);
  camera.position.set(0, 200, 200);
  camera.lookAt(0, 0, 0);
  return { scene, camera };
}
