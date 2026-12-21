import {
  DirectionalLight,
  FogExp2,
  HemisphereLight,
  PCFShadowMap,
  WebGLRenderer,
} from "three";
import { OrbitControls } from "three/addons/controls/OrbitControls.js";
import { createView, followSun } from "./scene.ts";
import { read, renderTown } from "./render";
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
controls.maxPolarAngle = Math.PI / 2 - 0.005;
controls.minDistance = 4;
controls.maxDistance = 900;
controls.screenSpacePanning = false;

const views: Record<string, number[]> = {
  Town: [175, 0, 75, 105, 266, 360],
  Market: [199, 3, 90, -32, 35, 39],
  Church: [139, 6, 105, -47, 32, 37],
  Priory: [207, 5, 157, -62, 48, 48],
  Bridge: [172, -1, -48, -64, 23, 33],
  Gate: [172, 10, -12, -19, 14, 40],
  Street: [94, 4, 84, -23, 0.5, 0],
  "Main street": [172, 1.45, 27, 0, 0.2, 24],
  Shopfront: [70.6, 1.4, 45, -2.4, 0.25, 5.45],
  Yard: [73.2, 0.85, 57.1, -1.1, 0.8, -5.9],
  Block: [87, 1, 63, 8, 49, 16],
  Garden: [47, 1, 155, 14, 24, 24],
  Cemetery: [129, 2, 155, 25, 26, 25],
  "Corner tower": [367, 8, 244, -18, 13, 20],
  "Under the hall": [206, 1.45, 114, 0, 0.2, 24],
  Mill: [190, -4, -29, 16, 10, 17],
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
const detail = menu("Detail", ["Auto", "Middle", "Near"]);
const market = menu("Market day", [
  "Weekly market",
  "Ordinary day",
  "Annual fair",
]);
bar.append(status);
document.body.append(bar);
const light = new DirectionalLight(0xffefd4, 2.3);
scene.add(light, light.target, new HemisphereLight(0xfffaf2, 0xb9a894, 1.35));
renderer.shadowMap.enabled = true;
renderer.shadowMap.type = PCFShadowMap;
light.castShadow = true;
light.shadow.mapSize.set(2048, 2048);
let drawing: Awaited<ReturnType<typeof renderTown>> | undefined;
function draw() {
  followSun(
    light,
    controls.target,
    camera.position.distanceTo(controls.target),
  );
  drawing?.update(
    camera,
    detail.value === "Near"
      ? "near"
      : detail.value === "Middle"
        ? "middle"
        : "auto",
    market.value === "Annual fair"
      ? "fair"
      : market.value === "Ordinary day"
        ? "ordinary"
        : "weekly",
  );
  renderer.render(scene, camera);
}
controls.addEventListener("change", draw);
detail.onchange = market.onchange = draw;
function resize(): void {
  renderer.setSize(window.innerWidth, window.innerHeight);
  camera.aspect = window.innerWidth / window.innerHeight;
  camera.fov = Math.min(82, 50 / Math.min(1, camera.aspect));
  camera.updateProjectionMatrix();
  draw();
}
window.addEventListener("resize", resize);
resize();
function move() {
  const [x = 0, y = 0, z = 0, dx = 0, dy = 0, dz = 0] = views[view.value] ?? [];
  controls.target.set(x, y, -z);
  const scale =
    view.value === "Town"
      ? Math.min(1.9, Math.max(1, 0.64 / camera.aspect))
      : 1;
  camera.position.set(x + scale * dx, y + scale * dy, -z + scale * dz);
  controls.update();
}
view.onchange = move;
move();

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
  drawing = await renderTown(renderer, pkg, town);
  scene.add(drawing.group);
  draw();
  detail.disabled = false;
  const { failures } = drawing;
  status.textContent = failures.length
    ? `${failures.length} drawing errors`
    : "";
  if (failures.length) console.warn(failures);
}
start().catch(failed);
