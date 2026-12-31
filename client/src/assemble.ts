/** Puts what a worker draws together with the meshes that the page loads. */
import { BufferAttribute, BufferGeometry } from "three";
import {
  appendMesh,
  empty,
  type Faces,
  type Placement,
  type VertexData,
} from "./geometry";

/** The vertices of each mesh by its path, with the names of their materials */
export type Models = Map<string, { material: string; vertices: VertexData }[]>;

/** Whether indices don't fit in 16 bits, where 65,535 ends a strip instead of being a corner */
function wide(index: ArrayLike<number>, base = 0) {
  for (let i = 0; i < index.length; i++)
    if (base + (index[i] ?? 0) >= 65535) return true;
  return false;
}
/** Put the vertices of the meshes in a surface after those of its faces. */
function geometry(faces: Faces, meshes: VertexData = empty()) {
  const g = new BufferGeometry();
  const corners = faces.position.length / 3,
    count = corners + meshes.position.length / 3;
  const set = (
    name: string,
    size: number,
    a?: ArrayLike<number>,
    b?: number[],
  ) => {
    const array = new Float32Array(count * size);
    if (a) array.set(a);
    if (b) array.set(b, corners * size);
    g.setAttribute(name, new BufferAttribute(array, size));
  };
  set("position", 3, faces.position, meshes.position);
  set("normal", 3, faces.normal, meshes.normal);
  set("uv", 2, faces.uv, meshes.uv);
  set("color", 3, faces.colour, meshes.colour);
  set("band", 3, faces.band, meshes.band);
  set("opening", 4, faces.opening, meshes.opening);
  set("lining", 3, faces.lining, meshes.lining);
  const start = faces.index.length;
  const List =
    wide(faces.index) || wide(meshes.index, corners)
      ? Uint32Array
      : Uint16Array;
  const index = new List(start + meshes.index.length);
  index.set(faces.index);
  for (const [i, corner] of meshes.index.entries())
    index[start + i] = corners + corner;
  g.setIndex(new BufferAttribute(index, 1));
  const moved = meshes.spans?.map((span) => ({
    ...span,
    start: start + span.start,
    end: start + span.end,
  }));
  const spans =
    faces.spans || moved
      ? [...(faces.spans ?? []), ...(moved ?? [])]
      : undefined;
  return { geometry: g, spans };
}
/** Join the faces and the meshes that are in each surface. */
export function assemble(
  buffers: Map<string, Faces>,
  instances: Placement[],
  models: Models,
) {
  const meshes = new Map<string, VertexData>();
  for (const instance of instances) {
    const { mesh } = instance;
    const parts = models.get(mesh.path);
    if (!parts) throw Error(`Missing model ${mesh.path}`);
    for (const { material, vertices } of parts) {
      const surface = mesh.bindings[material];
      if (!surface) throw Error(`Missing binding ${material}`);
      const b = meshes.get(surface) ?? empty();
      meshes.set(surface, b);
      appendMesh(b, vertices, instance);
    }
  }
  const surfaces = new Set([...buffers.keys(), ...meshes.keys()]);
  return new Map(
    Array.from(surfaces, (id) => [
      id,
      geometry(buffers.get(id) ?? empty(), meshes.get(id)),
    ]),
  );
}
