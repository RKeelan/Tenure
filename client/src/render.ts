import {
  BufferGeometry,
  Float32BufferAttribute,
  Group,
  Matrix3,
  Mesh,
  Vector3,
  type WebGLRenderer,
} from "three";
import { MeshoptDecoder } from "three/addons/libs/meshopt_decoder.module.js";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import type { Mesh as Model, Detail } from "./buildings";
import { appendMesh, empty, type VertexData, type drawTown } from "./geometry";
import { Surfaces } from "./materials";
import type { Package, Town } from "./town";

export async function decode(model: Model, bytes: ArrayBuffer) {
  const loader = new GLTFLoader().setMeshoptDecoder(MeshoptDecoder);
  const { scene } = await loader.parseAsync(bytes, "");
  scene.updateMatrixWorld(true);
  const primitives: { material: string; vertices: VertexData }[] = [];
  let triangles = 0;
  scene.traverse((node) => {
    if (!(node instanceof Mesh)) return;
    const g: BufferGeometry = node.geometry;
    const { position, normal, uv, color } = g.attributes;
    const material: string = node.material.name;
    if (
      !position ||
      !normal ||
      !uv ||
      !color ||
      !g.index ||
      !model.bindings[material]
    )
      throw Error(`Invalid primitive ${model.path}`);
    const vertices = empty(),
      n = new Matrix3().getNormalMatrix(node.matrixWorld),
      v = new Vector3();
    for (let i = 0; i < position.count; i++) {
      vertices.position.push(
        ...v
          .fromBufferAttribute(position, i)
          .applyMatrix4(node.matrixWorld)
          .toArray(),
      );
      vertices.normal.push(
        ...v.fromBufferAttribute(normal, i).applyNormalMatrix(n).toArray(),
      );
      vertices.uv.push(uv.getX(i), 1 - uv.getY(i));
      vertices.colour.push(color.getX(i), color.getY(i), color.getZ(i));
    }
    for (const index of g.index.array) vertices.index.push(index);
    triangles += g.index.count / 3;
    primitives.push({ material, vertices });
  });
  if (triangles !== model.triangles)
    throw Error(`Incorrect triangle count ${model.path}`);
  return primitives;
}
export function geometry(b: VertexData) {
  const g = new BufferGeometry();
  const set = (name: string, size: number, values?: number[]) => {
    const array = values ?? new Float32Array((b.position.length / 3) * size);
    g.setAttribute(name, new Float32BufferAttribute(array, size));
  };
  set("position", 3, b.position);
  set("normal", 3, b.normal);
  set("uv", 2, b.uv);
  set("color", 3, b.colour);
  set("band", 3, b.band);
  set("opening", 4, b.opening);
  set("lining", 3, b.lining);
  g.setIndex(b.index);
  return g;
}
export async function read(name: string) {
  if (!/^[\w-]+\.(json|glb)$/.test(name))
    throw Error(`Invalid package path ${name}`);
  const response = await fetch(`town/${name}`);
  if (!response.ok) throw Error(`${name} (${response.status})`);
  return response;
}
function generate(pkg: Package, town: Town, detail: Detail) {
  const worker = new Worker("./town-worker.js", { type: "module" });
  return new Promise<ReturnType<typeof drawTown>>((resolve, reject) => {
    worker.onmessage = (e) => resolve(e.data);
    worker.onerror = (e) => reject(Error(e.message));
    worker.onmessageerror = () => reject(Error("Invalid town geometry"));
    worker.postMessage({ pkg, town, detail });
  }).finally(() => worker.terminate());
}
export async function renderTown(
  renderer: WebGLRenderer,
  pkg: Package,
  town: Town,
  detail: Detail,
) {
  if (pkg.id !== town.ruleset) throw Error(`Wrong tileset for ${town.city}`);
  const { buffers, instances, failures } = await generate(pkg, town, detail);
  const models = new Map<string, ReturnType<typeof decode>>();
  for (const { mesh } of instances) {
    if (!models.has(mesh.path))
      models.set(
        mesh.path,
        read(mesh.path).then(async (r) => decode(mesh, await r.arrayBuffer())),
      );
  }
  await Promise.all(models.values());
  for (const instance of instances) {
    const { mesh } = instance;
    const parts = await models.get(mesh.path);
    if (!parts) throw Error(`Missing model ${mesh.path}`);
    for (const { material, vertices } of parts) {
      const surface = mesh.bindings[material];
      if (!surface) throw Error(`Missing binding ${material}`);
      const b = buffers.get(surface) ?? empty();
      buffers.set(surface, b);
      appendMesh(b, vertices, instance);
    }
  }
  const surfaces = new Surfaces(renderer);
  const group = new Group();
  try {
    await Promise.all(
      Array.from(buffers, async ([id, b]) => {
        const finish = pkg.materials.surfaces[id];
        if (!finish) throw Error(`Missing surface ${id}`);
        const mesh = new Mesh(geometry(b), await surfaces.load(finish));
        mesh.castShadow = mesh.receiveShadow = true;
        mesh.name = id;
        group.add(mesh);
      }),
    );
    return { group, failures };
  } finally {
    surfaces.dispose();
  }
}
export function disposeTown(group: Group) {
  group.removeFromParent();
  for (const mesh of group.children) {
    if (!(mesh instanceof Mesh)) continue;
    mesh.geometry.dispose();
    const m = mesh.material;
    m.map?.dispose();
    m.normalMap?.dispose();
    m.aoMap?.dispose();
    m.dispose();
  }
}
