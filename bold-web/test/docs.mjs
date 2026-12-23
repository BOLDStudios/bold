// Compiles every whole program and app in the docs.
//   node bold-web/test/docs.mjs
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "../..");
const { compile } = createRequire(import.meta.url)("../bld-web.js");
let checked = 0, failed = 0;
for (const doc of ["docs/LEARN-BOLD.md", "docs/BOLD-SPEC.md", "README.md"]) {
  const lines = readFileSync(join(root, doc), "utf8").split("\n").concat("");
  for (let i = 0; i < lines.length; i++) {
    if (!lines[i].startsWith("    ")) continue;
    const from = i;
    while (lines[i].startsWith("    ") || lines[i].trim() === "" && i < lines.length - 1) i++;
    const text = lines.slice(from, i).map(l => l.slice(4)).join("\n").trimEnd() + "\n";
    if (!/^fn main\(\)/m.test(text) && !(text.startsWith('app "') && /^page /m.test(text))) continue;
    checked++;
    for (const e of compile.call({ op: "build", main: "sample.bold", files: { "sample.bold": text } }).errors ?? []) {
      if (/^runtime/.test(e.kind)) continue;
      failed++;
      console.log(`${doc}:${from + e.line}  ${e.message}`);
    }
  }
}
console.log(`${failed ? "FAILED" : "ok  "} ${checked} programs in the docs, ${failed} problems`);
process.exit(failed ? 1 : 0);
