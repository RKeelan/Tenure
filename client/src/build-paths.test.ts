import { expect, test } from "bun:test";
import { privatePath } from "./build-paths";

test("a path of the PC that built a file is found", () => {
  const find = (text: string, others?: string[]) =>
    privatePath(new TextEncoder().encode(`\0start ${text}\0end`), others);
  expect(find("C:\\Users\\ada\\src\\lib.rs")).toBe("/Users/ada");
  expect(find("/home/ada/.cargo/lib.rs")).toBe("/home/ada");
  expect(find("D:\\cargo\\registry\\src\\index\\a.rs")).toBe(
    "D:/cargo/registry/src",
  );
  expect(find("E:\\work\\tenure\\a.rs", ["E:\\work\\tenure"])).toBe(
    "E:\\work\\tenure",
  );
  expect(find("/home/李/src/tenure/a.rs")).toBe("/home/李");
  expect(find("/srv/josé b/a.rs", ["/srv/josé b"])).toBe("/srv/josé b");
  expect(find(String.raw`"C:\\Users\\ada\\a.rs"`)).toBe("/Users/ada");
  expect(find(String.raw`"E:\\work\\a.rs"`, ["E:\\work"])).toBe("E:\\work");
  expect(
    find("/crates/index/serde/lib.rs /tenure/crates/a.rs /rustc/1/a.rs"),
  ).toBeUndefined();
});
