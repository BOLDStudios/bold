// Builds site/terminal.html, BOLD Code: the real BOLD compiler (bld.wasm,
// rebuilt by build-wasm.sh), an editor, a terminal and a live preview, in one
// page. Its projects are the folders in workspace/ and examples/.
"use strict";
const fs = require("fs");
const path = require("path");
const zlib = require("zlib");

const read = f => fs.readFileSync(path.join(__dirname, f), "utf8");
const gather = (dir, at = "") => fs.readdirSync(path.join(__dirname, dir, at), { withFileTypes: true }).reduce((all, x) => {
  const f = at + x.name;
  if (x.isDirectory()) return { ...all, ...gather(dir, f + "/") };
  return x.name.endsWith(".bold") ? { ...all, [f]: read(dir + "/" + f) } : all;
}, {});
const shade = (a, b) => `linear-gradient(135deg,${a},${b})`;
const project = (id, name, sub, group, mono, color, more = {}) => ({ id, name, sub, group, mono, color, files: more.files || gather("workspace/" + id), sample: more.sample });

const PROJECTS = [
  project("bold-social", "BOLD Social", "Accounts, a live feed and prayer", "core", "SO", shade("#fb7185", "#e11d48"), { files: gather("examples/social"), sample: JSON.parse(read("examples/social/app.sample.json")) }),
  project("bold-ventures", "BOLD Ventures", "Parent company HQ", "core", "BV", shade("#f0c975", "#d9a94b")),
  project("bold-studios", "BOLD Studios", "Creative and platform builds", "core", "BS", shade("#c084fc", "#7c3aed")),
  project("bold-one", "BOLD One", "Identity and subscriptions", "core", "B1", shade("#60a5fa", "#2563eb")),
  project("bold-foundation", "BOLD Foundation", "A giving ledger", "core", "BF", shade("#4ade80", "#16a34a")),
  project("asap-preach", "ASAP Preach Music", "Artist site", "client", "AP", shade("#f97316", "#c2410c")),
  project("oppscore", "OppScore", "Accountability scoring", "client", "OS", shade("#94a3b8", "#475569")),
  project("galileyo", "Galileyo Studios", "A live community room", "client", "GS", shade("#22d3ee", "#0e7490")),
  project("his-glory", "His Glory Music", "Artist site", "client", "HG", shade("#facc15", "#a16207"), { files: { "app.bold": read("examples/his-glory.bold") } }),
  project("dashboard", "Studio dashboard", "Tables, charts and dialogs", "learn", "SD", shade("#a5b4fc", "#4f46e5"), { files: { "app.bold": read("examples/studio.bold") } }),
  project("learn", "First programs", "Functions, lists and structs", "learn", "FP", shade("#a7f3d0", "#0d9488")),
];
// The comment about building from a checkout means nothing in here.
const social = PROJECTS[0].files;
social["app.bold"] = social["app.bold"].replace(/\/\/ Try it:[\s\S]*?\n\n/, "\n").replace(/^(\/\/.*\n)+\n+/, m => m.trimEnd() + "\n\n");

// Safe inside a <script> tag.
const inline = v => JSON.stringify(v).replace(/</g, "\\u003c");
const code = s => s.replace(/<\/script/gi, "<\\/script");
const wasm = zlib.gzipSync(fs.readFileSync(path.join(__dirname, "bld.wasm")), { level: 9 }).toString("base64");

const script = `${code(read("live.js"))}
${code(read("terminal.js"))}
(async function () {
  // The BOLD compiler: the same Rust code as bld, as WebAssembly.
  ${require("./bld-web.js").load.toString()}
  var packed = Uint8Array.from(atob("${wasm}"), function (c) { return c.charCodeAt(0); });
  var bytes = await new Response(new Blob([packed]).stream().pipeThrough(new DecompressionStream("gzip"))).arrayBuffer();
  boldCode(${inline(PROJECTS)}, load(bytes).call);
})();`;

const out = process.argv[2] || path.join(__dirname, "../site/terminal.html");
fs.writeFileSync(out, read("terminal.src.html").replace("/*SCRIPT*/", () => script));
console.log(`built ${path.relative(process.cwd(), out)} (${(fs.statSync(out).size / 1024).toFixed(0)} KB, ${PROJECTS.length} projects)`);
