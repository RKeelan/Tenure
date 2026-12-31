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

// The address can ask for the worker that draws in WebAssembly.
const wasm =
  new URLSearchParams(window.location.search).get("worker") === "wasm";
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
const view = menu("Location", []);
const detail = menu("Detail", ["Auto", "Middle", "Near"]);
const market = menu("Market day", []);
view.hidden = market.hidden = true;
let views: NonNullable<Town["views"]> = {};
let days: NonNullable<Town["markets"]> = [];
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
    days[market.selectedIndex]?.groups ?? [],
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
    view.selectedIndex === 0
      ? Math.min(1.9, Math.max(1, 0.64 / camera.aspect))
      : 1;
  camera.position.set(x + scale * dx, y + scale * dy, -z + scale * dz);
  controls.update();
}
view.onchange = move;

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
  const city = await response.text();
  const town: Town = JSON.parse(city);
  views = town.views ?? {};
  for (const name of Object.keys(views)) view.add(new Option(name));
  days = town.markets ?? [];
  for (const day of days) market.add(new Option(day.label));
  view.hidden = view.length < 2;
  market.hidden = market.length < 2;
  controls.maxDistance = Math.max(
    900,
    ...Object.values(views).map((v) => 2 * Math.hypot(...v.slice(3))),
  );
  move();
  const text = await (await read("package.json")).text();
  const pkg: Package = JSON.parse(text);
  const texts = wasm ? { pkg: text, town: city } : undefined;
  drawing = await renderTown(renderer, pkg, town, texts);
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
