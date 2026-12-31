import {
  DynamicDrawUsage,
  type BufferGeometry,
  type PerspectiveCamera,
  Group,
  Matrix3,
  Mesh,
  Vector3,
  type WebGLRenderer,
} from "three";
import { MeshoptDecoder } from "three/addons/libs/meshopt_decoder.module.js";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import type { Mesh as Model, Detail } from "./buildings";
import { assemble, type Models } from "./assemble";
import { empty, type Placement, type VertexData } from "./geometry";
import { selectDetail, selectIndices, type Mode } from "./detail";
import { Surfaces } from "./materials";
import type { Package, Town } from "./town";
import type { Texts } from "./wasm-town";
import { generate } from "./worker";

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
export async function read(name: string) {
  if (!/^[\w-]+\.(json|glb)$/.test(name))
    throw Error(`Invalid package path ${name}`);
  const response = await fetch(`town/${name}`);
  if (!response.ok) throw Error(`${name} (${response.status})`);
  return response;
}
export async function load(
  instances: Placement[],
  read: (mesh: Model) => Promise<ArrayBuffer>,
): Promise<Models> {
  const meshes = new Map<string, Model>();
  for (const { mesh } of instances)
    if (!meshes.has(mesh.path)) meshes.set(mesh.path, mesh);
  return new Map(
    await Promise.all(
      Array.from(
        meshes,
        async ([path, mesh]) =>
          [path, await decode(mesh, await read(mesh))] as const,
      ),
    ),
  );
}
export async function renderTown(
  renderer: WebGLRenderer,
  pkg: Package,
  town: Town,
  texts?: Texts,
) {
  if (pkg.id !== town.ruleset) throw Error(`Wrong tileset for ${town.city}`);
  const { buffers, instances, failures, subjects } = await generate(
    pkg,
    town,
    texts,
  );
  const models = await load(instances, async (mesh) =>
    (await read(mesh.path)).arrayBuffer(),
  );
  const drawn = assemble(buffers, instances, models);
  const surfaces = new Surfaces(renderer);
  const group = new Group();
  let levels: (Detail | undefined)[] = [];
  const updates: ((levels: (Detail | undefined)[]) => void)[] = [];
  function update(camera: PerspectiveCamera, mode: Mode, groups: string[]) {
    const { x, y, z } = camera.position;
    const fov = camera.getEffectiveFOV();
    const next = subjects.map((s, i) => {
      if (s.market && !groups.includes(s.market)) return undefined;
      return mode === "auto"
        ? selectDetail(s, [x, -z, y], fov, levels[i])
        : mode;
    });
    if (next.length === levels.length && next.every((v, i) => v === levels[i]))
      return;
    levels = next;
    for (const update of updates) update(levels);
  }
  try {
    await Promise.all(
      Array.from(drawn, async ([id, { geometry, spans }]) => {
        const finish = pkg.materials.surfaces[id];
        if (!finish) throw Error(`Missing surface ${id}`);
        const mesh = new Mesh(geometry, await surfaces.load(finish));
        const index = mesh.geometry.index;
        if (spans && index) {
          const source = index.array;
          if (!(source instanceof Uint16Array || source instanceof Uint32Array))
            throw Error("Invalid indices");
          const output = source.slice();
          index.array = output;
          index.setUsage(DynamicDrawUsage);
          updates.push((levels) => {
            const count = selectIndices(source, output, spans, levels);
            mesh.geometry.setDrawRange(0, count);
            index.needsUpdate = true;
          });
        }
        mesh.castShadow = mesh.receiveShadow = true;
        mesh.name = id;
        group.add(mesh);
      }),
    );
    return { group, failures, update };
  } finally {
    surfaces.dispose();
  }
}
