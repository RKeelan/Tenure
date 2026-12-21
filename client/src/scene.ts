import {
  type DirectionalLight,
  type Vector3,
  Color,
  PerspectiveCamera,
  Scene,
} from "three";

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

export function followSun(
  light: DirectionalLight,
  target: Vector3,
  distance: number,
) {
  const radius = Math.min(600, Math.max(48, distance * 0.85));
  light.target.position.copy(target);
  light.position.set(-130, 320, 190).add(target);
  const shadow = light.shadow;
  shadow.normalBias = Math.min(0.1, radius / shadow.mapSize.x);
  shadow.bias = -Math.max(0.000025, (0.0015 * radius) / shadow.mapSize.x);
  Object.assign(shadow.camera, {
    left: -radius,
    right: radius,
    bottom: -radius,
    top: radius,
    near: 1,
    far: 900,
  });
  shadow.camera.updateProjectionMatrix();
}
