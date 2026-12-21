import {
  DirectionalLight,
  FogExp2,
  Group,
  HemisphereLight,
  PCFShadowMap,
  WebGLRenderer,
} from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { createView } from "./scene.ts";
import { disposeTown, read, renderTown } from "./render";
import type { Package, Town } from "./town";

// Paving and the ground below it are only centimetres apart, even
// when the camera is hundreds of metres above the town.
const renderer = new WebGLRenderer({
  antialias: true,
  logarithmicDepthBuffer: true,
});
renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
document.body.appendChild(renderer.domElement);
const { scene, camera } = createView(window.innerWidth / window.innerHeight);
scene.fog = new FogExp2(0xdce2d9, 0.00063);
const controls = new OrbitControls(camera, renderer.domElement);
controls.maxPolarAngle = Math.PI / 2 - 0.035;
controls.minDistance = 4;
controls.maxDistance = 900;
controls.screenSpacePanning = false;
const draw = () => renderer.render(scene, camera);
controls.addEventListener("change", draw);
function resize(): void {
  renderer.setSize(window.innerWidth, window.innerHeight);
  camera.aspect = window.innerWidth / window.innerHeight;
  camera.updateProjectionMatrix();
  draw();
}
window.addEventListener("resize", resize);
resize();

const views: Record<string, number[]> = {
  Town: [175, 0, 75, 105, 266, 360],
  Market: [199, 3, 90, -32, 35, 39],
  Church: [139, 6, 105, -47, 32, 37],
  Priory: [207, 5, 157, -62, 48, 48],
  Bridge: [172, -1, -48, -64, 23, 33],
  Gate: [172, 10, -12, -19, 14, 40],
  Street: [94, 4, 84, -23, 0.5, 0],
  Mill: [190, 3, -29, 18, 11, 19],
};
const status = document.createElement("output");
const bar = document.createElement("nav");
bar.setAttribute("aria-label", "Town view");
function menu(label: string, options: string[]) {
  const select = document.createElement("select");
  select.setAttribute("aria-label", label);
  for (const option of options) select.add(new Option(option));
  bar.append(select);
  return select;
}
const view = menu("Location", Object.keys(views));
const detail = menu("Detail", ["Middle", "Near"]);
bar.append(status);
document.body.append(bar);
const light = new DirectionalLight(0xffefd4, 2.3);
scene.add(light, light.target, new HemisphereLight(0xfffaf2, 0xb9a894, 1.35));
renderer.shadowMap.enabled = true;
renderer.shadowMap.type = PCFShadowMap;
light.castShadow = true;
light.shadow.mapSize.set(2048, 2048);
light.shadow.normalBias = 0.08;
light.shadow.bias = -0.0002;
function move() {
  const [x = 0, y = 0, z = 0, dx = 0, dy = 0, dz = 0] = views[view.value] ?? [];
  controls.target.set(x, y, -z);
  camera.position.set(x + dx, y + dy, -z + dz);
  const radius = view.value === "Town" ? 280 : 95;
  light.position.set(x - 130, 320, 190 - z);
  light.target.position.copy(controls.target);
  Object.assign(light.shadow.camera, {
    left: -radius,
    right: radius,
    top: radius,
    bottom: -radius,
    near: 1,
    far: 800,
  });
  light.shadow.camera.updateProjectionMatrix();
  controls.update();
  draw();
}
view.onchange = move;
move();
let group = new Group();
function failed(error: unknown) {
  console.error(error);
  status.textContent = "Town loading failed";
}
async function start() {
  status.textContent = "Loading town…";
  detail.disabled = true;
  const response = await fetch("town/city.json");
  if (
    response.status === 404 ||
    response.headers.get("content-type")?.includes("text/html")
  ) {
    bar.replaceChildren(status);
    status.textContent = "No town loaded";
    return;
  }
  if (!response.ok) throw Error(response.statusText);
  const town: Town = await response.json();
  const pkg: Package = await (await read("package.json")).json();
  async function load() {
    detail.disabled = true;
    status.textContent = "Loading town…";
    try {
      const next = await renderTown(
        renderer,
        pkg,
        town,
        detail.value === "Near" ? "near" : "middle",
      );
      disposeTown(group);
      group = next.group;
      scene.add(group);
      draw();
      status.textContent = next.failures.length
        ? `${next.failures.length} drawing errors`
        : "";
      if (next.failures.length) console.warn(next.failures);
    } finally {
      detail.disabled = false;
    }
  }
  detail.onchange = () => load().catch(failed);
  await load();
}
start().catch(failed);
