import {
  Color,
  DoubleSide,
  MeshStandardMaterial,
  RepeatWrapping,
  ShaderChunk,
  SRGBColorSpace,
  type WebGLRenderer,
  type Texture,
} from "three";
import { KTX2Loader } from "three/addons/loaders/KTX2Loader.js";
import type { Finish, MapFile } from "./town";

// Generated coordinates have V up. KTX2 data begins at the top row.
// Differentiate in continuous coordinates before wrapping atlas cells.
const sampling = `
varying vec3 pattern;
vec4 atlas(sampler2D imageMap,vec2 p){
  if(pattern.y>0.) p.y=pattern.x+pattern.y*pattern.z;
  if(pattern.y<0.) p=vec2(pattern.z*.25,p.y-1.-pattern.y);
  vec2 dx=dFdx(p),dy=dFdy(p);
  if(pattern.y>0.) p.y=pattern.x+pattern.y*fract(pattern.z);
  if(pattern.y<0.){
    uint shift=2u*uint(floor(pattern.z));
    uint column=(uint(round(pattern.x))>>shift)&3u;
    p.x=.25*(float(column)+fract(pattern.z));
  }
  return textureGrad(imageMap,vec2(p.x,1.-p.y),vec2(dx.x,-dx.y),vec2(dy.x,-dy.y));
}
`;
const recess = `
bool sideHit=false;
vec3 sideNormal=vec3(0.);
#ifdef USE_MAP
  vec2 dx=dFdx(vMapUv),dy=dFdy(vMapUv);
  vec2 size=fwidth(vMapUv)/max(vec2(1.e-6),fwidth(mouth.xy));
#endif
if(mouth.z!=0. && all(lessThanEqual(abs(mouth.xy-.5),vec2(.5)))){
  vec3 up=viewMatrix[1].xyz;
  vec3 face=normalize(vNormal);
  vec3 across=normalize(cross(up,face));
  vec2 ray=vec2(dot(vViewPosition,across),dot(vViewPosition,up))*abs(mouth.zw)/max(.001,dot(vViewPosition,face));
  vec2 distanceToEdge=mix(1.-mouth.xy,mouth.xy,step(vec2(0.),ray));
  vec2 hit=distanceToEdge/max(vec2(1.e-6),abs(ray));
  float depth=min(hit.x,hit.y);
  sideHit=depth<1.;
  if(sideHit){
    sideNormal=hit.x<hit.y?sign(ray.x)*across:sign(ray.y)*up;
    diffuseColor=vec4(recessColour*(1.-.5*depth),1.);
  }else if(mouth.w>0.)discard;
  #ifdef USE_MAP
    else if(mouth.z>0.){
      vec2 projected=vMapUv-ray*size;
      diffuseColor=vec4(diffuse*vColor.rgb,opacity)*textureGrad(map,vec2(projected.x,1.-projected.y),vec2(dx.x,-dx.y),vec2(dy.x,-dy.y));
    }
  #endif
}
`;

export function finish(
  f: Finish,
  map: Texture | null,
  normalMap: Texture | null,
  orm: Texture | null,
) {
  const material = new MeshStandardMaterial({
    color: new Color(...f.colour),
    emissive: new Color(...f.emissive),
    emissiveIntensity: f.strength,
    roughness: f.roughness,
    metalness: f.metalness,
    opacity: f.opacity,
    transparent: f.alpha === "blend",
    depthWrite: f.alpha !== "blend",
    alphaTest: f.cutoff,
    side: DoubleSide,
    vertexColors: true,
    map,
    normalMap,
    aoMap: orm,
    roughnessMap: orm,
    metalnessMap: orm,
  });
  material.onBeforeCompile = (shader) => {
    const vars = "varying vec4 mouth; varying vec3 recessColour;\n";
    shader.vertexShader =
      vars +
      "attribute vec3 band; attribute vec4 opening; attribute vec3 lining; varying vec3 pattern;\n" +
      shader.vertexShader.replace(
        "#include <begin_vertex>",
        "#include <begin_vertex>\npattern=band; mouth=opening; recessColour=lining;",
      );
    shader.fragmentShader =
      vars +
      sampling +
      shader.fragmentShader
        .replace(
          "#include <alphatest_fragment>",
          `${recess}\n#include <alphatest_fragment>`,
        )
        .replace(
          "#include <normal_fragment_maps>",
          "#include <normal_fragment_maps>\nif(sideHit)normal=sideNormal;",
        );
    for (const chunk of [
      "map_fragment",
      "normal_fragment_maps",
      "roughnessmap_fragment",
      "metalnessmap_fragment",
      "aomap_fragment",
    ] as const) {
      shader.fragmentShader = shader.fragmentShader.replace(
        `#include <${chunk}>`,
        ShaderChunk[chunk].replaceAll("texture2D(", "atlas("),
      );
    }
  };
  return material;
}

export class Surfaces {
  private loader: KTX2Loader;
  private textures = new Map<string, Promise<Texture>>();
  constructor(renderer: WebGLRenderer) {
    this.loader = new KTX2Loader()
      .setTranscoderPath("town/")
      .setWorkerLimit(2)
      .detectSupport(renderer);
  }
  private texture(m: MapFile | undefined, srgb = false) {
    if (!m) return null;
    const cached = this.textures.get(m.path);
    if (cached) return cached;
    const loading = this.loader.loadAsync(`town/${m.path}`).then((t) => {
      if (t.image.width !== m.width || t.image.height !== m.height)
        throw Error(`Incorrect image dimensions ${m.path}`);
      if (srgb) t.colorSpace = SRGBColorSpace;
      t.wrapS = t.wrapT = RepeatWrapping;
      t.anisotropy = 4;
      return t;
    });
    this.textures.set(m.path, loading);
    return loading;
  }
  async load(f: Finish) {
    const [map, normal, orm] = await Promise.all([
      this.texture(f.baseColour, true),
      this.texture(f.normal),
      this.texture(f.orm),
    ]);
    return finish(f, map, normal, orm);
  }
  dispose() {
    this.loader.dispose();
  }
}
