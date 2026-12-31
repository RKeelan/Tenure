/** The loader that wasm-pack makes for `crates/tenure-town-wasm` */
declare module "tenure-town-wasm" {
  export default function load(options: {
    module_or_path: Response;
  }): Promise<unknown>;
  export const Drawing: new (
    pkg: string,
    town: string,
  ) => import("./wasm-town").Drawing;
}
