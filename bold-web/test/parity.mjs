// A BOLD program must behave the same in bld and as JavaScript.
//   node bold-web/test/parity.mjs
import { execFileSync } from "node:child_process";
import { mkdtempSync, readdirSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";
import assert from "node:assert/strict";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "../..");
const bld = process.env.BLD || join(root, "bld/target/release/bld");
const { compile } = createRequire(import.meta.url)("../bld-web.js");
const out = mkdtempSync(join(tmpdir(), "bold-"));
const read = f => readFileSync(f, "utf8");
const quiet = { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"] };

for (const dir of ["bld/tests/programs", "bld/examples"]) {
  for (const f of readdirSync(join(root, dir)).filter(f => f.endsWith(".bold"))) {
    const file = join(root, dir, f);
    const native = execFileSync(bld, ["run", file], quiet);
    execFileSync(bld, ["build", file, out], quiet);
    assert.equal(execFileSync("node", [join(out, f.replace(".bold", ".js"))], quiet), native, f + " as JavaScript");
    assert.equal(compile(read(file)).output, native, f + " in WebAssembly");
    console.log("ok   " + f);
  }
}
{
  // An app in several files.
  const dir = join(here, "world"), files = Object.fromEntries(["app", "parts/data", "parts/cards"].map(f => [f + ".bold", read(join(dir, f + ".bold"))]));
  execFileSync(bld, ["build", join(dir, "app.bold"), out], quiet);
  assert.equal(compile.call({ op: "build", release: true, main: "app.bold", files }).html, read(join(out, "index.html")), "world in WebAssembly");
  console.log("ok   world/app.bold");
}
for (const f of ["his-glory.bold", "pipeline.bold", "feed.bold", "live-data.bold", "wall.bold", "studio.bold"]) {
  const file = join(root, "bold-web/examples", f);
  execFileSync(bld, ["build", file, out], quiet);
  assert.equal(compile(read(file)).html, read(join(out, "index.html")), f + " in WebAssembly");
  console.log("ok   " + f);
}
