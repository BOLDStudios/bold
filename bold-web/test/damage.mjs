// Damages real programs at random, thousands of times. Whatever it is given,
// the compiler must answer (never crash or hang), and anything it accepts
// must come out as valid JavaScript.
//   node bold-web/test/damage.mjs [seed] [count]
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "../..");
const { load } = createRequire(import.meta.url)("../bld-web.js");
const wasm = readFileSync(join(root, "bold-web/bld.wasm"));
const seeds = [
  "bold-web/examples/feed.bold", "bold-web/examples/wall.bold", "bold-web/examples/studio.bold", "bold-web/examples/pipeline.bold", "bold-web/examples/live-data.bold",
  "bold-web/examples/his-glory.bold", "bold-web/test/features.bold", "bold-web/test/more.bold",
  "bld/tests/programs/language.bold", "bld/examples/lists.bold", "bold-web/test/stage/stage.bold", "bold-web/test/stage/members.bold",
].map(f => ({ main: "a.bold", files: { "a.bold": readFileSync(join(root, f), "utf8") } }));
// Apps in several files. Any one of them may be damaged.
for (const [dir, parts] of [["bold-web/examples/social", ["app", "data", "cards"]], ["bold-web/test/world", ["app", "parts/data", "parts/cards"]], ["bold-web/workspace/galileyo", ["app"]], ["bold-web/workspace/bold-studios", ["app", "pages/contact", "pages/services"]]]) {
  const app = { main: "app.bold", files: Object.fromEntries(parts.map(f => [f + ".bold", readFileSync(join(root, dir, f + ".bold"), "utf8")])) };
  seeds.push(app, app);
}
const pieces = ["{", "}", "(", ")", "[", "]", "\"", "\\", "if", "else", "each x in ", "state ", "saved ", "load x: [Int] from ", "component A()", "slot", "A()", "0", "-1", "99999999999999999999", ".", "..", ",", ":", "=", "==", "\n", "\n  ", "\t", "é", "😀", "do ", "bind ", "  ", "//", "{count}", "fn ", "action ", "struct ", "()", "[]", " by ", " from ", " goto ", "theme ", "accent \"#000\"", " small", " top", "send ", " to ", " then ", " as \"PUT\"", "server \"/x\"", "header \"A\" ", " secret", " => ", "x => ", ".filter(x => ", ".sortBy(", ".take(", " icon \"star\"", " icon ", " round", "dialog \"A\" bind ", "tabs \"A\" bind ", "table \"A\" ", "line \"A\" ", "layout sidebar", "option \"A\"", "import \"cards.bold\"", "import \"a.bold\"", "import \"../x.bold\"", "page P(id: Int) at \"/p/{id}\"", "goto P(1)", " goto back", "video \"a\" \"b\" ", "audio \"a\" \"b\" ", " poster \"p\"", " captions ", " auto", " loop", "gallery 4", "gallery\n    image \"a\"", "search \"A\" ", "result \"A\" ", "reached do ", " reveal", " installable", "installApp()", "canInstall", " as \"x-{p.id}\"", "toast \"A\"", "toast \"A\" \"B\" do ", "menu \"A\" icon \"more\"", "chart \"A\" bars", "point \"A\" at ", "progress \"A\" at 1 of ", "photo \"A\" bind ", "every 1 minute do ", "key \"k\" do ", "now()", "ago(1, 2)", "base \"dev\"", "one \"id\" only", "collection a of A", "read owner", "photos", "shared a from posts mine take 5 oldest every 3 seconds", " where id == ", "add ", "change ", "remove ", " in posts", " from posts", "more feed", "account.", "SignIn()", "look", "theme midnight and light", " narrow", " plain", " bright", "skeleton 3"];

let seed = +process.argv[2] || 1;
const count = +process.argv[3] || 20000;
const rand = n => (seed = (seed * 48271) % 2147483647) % n;
let compile = load(wasm), accepted = 0, refused = 0;
const failures = [];

for (let i = 0; i < count; i++) {
  const { main, files } = seeds[rand(seeds.length)], hit = Object.keys(files)[rand(Object.keys(files).length)];
  let text = files[hit];
  for (let edits = 1 + rand(3); edits > 0; edits--) {
    const at = rand(text.length), lines = text.split("\n");
    switch (rand(5)) {
      case 0: text = text.slice(0, at) + text.slice(at + 1 + rand(12)); break;
      case 1: text = text.slice(0, at) + pieces[rand(pieces.length)] + text.slice(at); break;
      case 2: lines.splice(rand(lines.length), 1); text = lines.join("\n"); break;
      case 3: lines.splice(rand(lines.length), 0, lines[rand(lines.length)]); text = lines.join("\n"); break;
      default: { const n = rand(lines.length); lines[n] = " ".repeat(rand(9)) + lines[n].trim(); text = lines.join("\n"); }
    }
  }
  try {
    const tidy = compile.call({ op: "format", text }).text; // never crashes, whatever it is given
    const result = compile.call({ op: "build", main, files: { ...files, [hit]: text } });
    if (!result.ok) { refused++; continue; }
    accepted++;
    // Formatting never changes what a program means, and doing it twice changes nothing.
    if (compile.call({ op: "format", text: tidy }).text !== tidy) failures.push(["formatting twice is not the same as once", text]);
    const again = compile.call({ op: "build", main, files: { ...files, [hit]: tidy } });
    if (again.html !== result.html || again.output !== result.output) failures.push(["formatting changed the program", text]);
    for (const script of (result.html || "").matchAll(/<script>([\s\S]*?)<\/script>/g)) {
      try { new Function(script[1]); } catch (e) { failures.push(["invalid JavaScript: " + e.message, text]); }
    }
  } catch (e) {
    failures.push(["the compiler crashed: " + e.message, text]);
    compile = load(wasm);
  }
}
for (const [why, text] of failures.slice(0, 3)) console.log(why + "\n" + text + "\n---");
console.log(`${failures.length ? "FAILED" : "ok  "} ${count} damaged programs: ${accepted} accepted, ${refused} refused, ${failures.length} failures`);
process.exit(failures.length ? 1 : 0);
