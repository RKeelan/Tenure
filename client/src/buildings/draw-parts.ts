import { type Builder, region, type Vertex, vertex } from "./drawing";
import { at, move } from "./geometry";
import type { Attachment } from "./parts";
import { arch } from "./shell";
import type { Detail, Point } from "./types";

export function drawParts(b: Builder, parts: Attachment[], detail: Detail) {
  for (const a of parts) {
    const key = b.key(a.role, a);
    const part = b.catalogue.parts[a.id];
    if (!part) throw new Error("Missing planned part");
    const drawing =
      b.reductions.includes("flat-parts") && "region" in part.middle
        ? part.middle
        : part[detail];
    const o = a.opening;
    const reveal = a.role === "surround" ? undefined : o?.row.reveal;
    const shader =
      o && reveal && b.reductions.includes("reveals")
        ? {
            depth: [
              ((reveal.panes ? -1 : 1) * reveal.depth) / o.width,
              ((reveal.backing === "face" ? -1 : 1) * reveal.depth) /
                (o.head - o.sill),
            ] as Point,
            lining: reveal.lining,
          }
        : undefined;
    const depth = shader ? 0 : (reveal?.depth ?? 0);
    const [x, y, z] = a.position;
    if (a.flashing) {
      const surface =
        "surface" in drawing
          ? drawing.surface
          : at(Object.values(drawing.bindings), 0);
      const key = b.key("flashing", a);
      const top = Math.max(z, ...a.flashing.map((p) => p[2])) + 0.04;
      for (const [i, p] of a.flashing.entries()) {
        const q = at(a.flashing, i + 1);
        b.face(key, surface, [
          { p },
          { p: q },
          { p: [q[0], q[1], top] },
          { p: [p[0], p[1], top] },
        ]);
      }
    }
    const out: Point = [a.axis[1], -a.axis[0]];
    const pos = (u: number, v: number, d: number) =>
      vertex(move(move([x, y], a.axis, u), out, d), z + v);
    const outline: Point[] = o
      ? [
          [-o.width / 2, 0],
          [o.width / 2, 0],
          ...arch(o, b.reductions.includes("facets"))
            .reverse()
            .map(([x, h]): Point => [x - o.centre, h - o.sill]),
        ]
      : [];
    if (o && reveal && depth) {
      const surface =
        "surface" in drawing
          ? drawing.surface
          : at(Object.values(drawing.bindings), 0);
      const side = (p: Point, d: number) => ({
        ...pos(...p, d),
        tint: reveal.lining,
      });
      for (const [i, p] of outline.entries()) {
        const q = at(outline, i + 1);
        b.face(key, surface, [
          side(p, 0),
          side(q, 0),
          side(q, -depth),
          side(p, -depth),
        ]);
      }
    }
    if ("path" in drawing) {
      b.instance(
        key,
        depth
          ? { ...a, position: [x - out[0] * depth, y - out[1] * depth, z] }
          : a,
        drawing,
        shader,
      );
      continue;
    }
    const rect = region(
      b.catalogue,
      b.surface(drawing.surface),
      drawing.region,
    );
    const width = drawing.size[0] * a.scale[0],
      height = drawing.size[1] * a.scale[1];
    const left = -drawing.pivot[0] * a.scale[0],
      bottom = -drawing.pivot[1] * a.scale[1];
    const points: Point[] =
      o && o.row.shape !== "flat"
        ? outline
        : [
            [left, bottom],
            [left + width, bottom],
            [left + width, bottom + height],
            [left, bottom + height],
          ];
    b.face(
      key,
      drawing.surface,
      points.map(([u, v]) => {
        const p: Vertex = pos(u, v, -depth);
        const s = (u - left) / width,
          t = (v - bottom) / height;
        p.uv = [rect.x + s * rect.w, rect.y + t * rect.h];
        if (shader) {
          p.opening = [s, t, ...shader.depth];
          p.lining = shader.lining;
        }
        return p;
      }),
    );
  }
}
