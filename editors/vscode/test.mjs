// Checks the grammar with the same engine VS Code uses: every example must
// tokenize, and the words that matter must get the right meaning.
import { readFileSync, readdirSync } from "node:fs";
import { createRequire } from "node:module";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";

const require = createRequire(import.meta.url);
const tm = require("vscode-textmate"), onig = require("vscode-oniguruma");
const here = dirname(fileURLToPath(import.meta.url));
await onig.loadWASM(readFileSync(require.resolve("vscode-oniguruma/release/onig.wasm")).buffer);
const registry = new tm.Registry({
  onigLib: Promise.resolve({ createOnigScanner: p => new onig.OnigScanner(p), createOnigString: s => new onig.OnigString(s) }),
  loadGrammar: async () => tm.parseRawGrammar(readFileSync(join(here, "syntaxes/bold.tmLanguage.json"), "utf8"), "bold.json"),
});
const grammar = await registry.loadGrammar("source.bold");

// The scopes of every word in some source, as [line, word, scopes].
function scopes(source) {
  let state = tm.INITIAL;
  const out = [];
  source.split("\n").forEach((line, n) => {
    const r = grammar.tokenizeLine(line, state);
    state = r.ruleStack;
    for (const t of r.tokens) out.push([n, line.slice(t.startIndex, t.endIndex), t.scopes.slice(1).join(" ")]);
  });
  return out;
}
function expect(source, word, scope, { not = false, line } = {}) {
  const found = scopes(source).filter(t => t[1] === word && (line === undefined || t[0] === line));
  assert.ok(found.length, `"${word}" is not a token of its own in: ${source}`);
  for (const t of found) assert.equal(t[2].includes(scope), !not, `"${word}" has scopes "${t[2]}", ${not ? "must not include" : "wanted"} ${scope}`);
}

const line = '  button "Add {plural(n, "like")}" small disabled !ready do addDeal(deal.id)';
expect(line, "button", "entity.name.tag");
expect(line, "small", "keyword.other.clause");
expect(line, "disabled", "keyword.other.clause");
expect(line, "do", "keyword.other.clause");
expect(line, "addDeal", "entity.name.function");
expect(line, "plural", "meta.embedded");
expect(line, "plural", "entity.name.function");
expect(line, "like", "string.quoted");
expect(line, "id", "variable.other.property");

const code = 'fn arrange(posts: [Post], show: String) -> [Post] {\n    mut top = 12.5\n    text = text + "a\\{b\\} \\q"\n    list[0] = small\n    return top // done\n}';
expect(code, "fn", "storage.type.function");
expect(code, "arrange", "entity.name.function");
expect(code, "Post", "entity.name.type");
expect(code, "String", "support.type");
expect(code, "12.5", "constant.numeric");
expect(code, "return", "keyword.control");
expect(code, "\\{", "constant.character.escape");
expect(code, "\\q", "invalid.illegal");
expect(code, "// done", "comment.line");
// Words that are clauses or elements in an app are ordinary names in code.
expect(code, " top ", "keyword", { not: true, line: 1 });
expect(code, "    text ", "entity.name.tag", { not: true });
expect(code, " small", "keyword", { not: true });

const app = 'app "Feed"\n  theme midnight\n    accent "#8b7cff"\nsaved state me = "You"\nload posts: [Post] from "https://x.test/{me.encoded()}"\ncomponent PostCard(p: Post)\n  each c in p.comments by c.id\n    text "{c.text}" strong\npage Home at "/"\n  // note\n  slot';
expect(app, "app", "keyword.declaration");
expect(app, "theme", "keyword.declaration");
expect(app, "accent", "support.type.property-name");
expect(app, "saved", "storage.modifier");
expect(app, "state", "keyword.declaration");
expect(app, "load", "keyword.declaration");
expect(app, "from", "keyword.other.clause");
expect(app, "encoded", "entity.name.function");
expect(app, "component", "keyword.declaration");
expect(app, "PostCard", "entity.name.type");
expect(app, "each", "keyword.control");
expect(app, "by", "keyword.control");
expect(app, "strong", "keyword.other.clause");
expect(app, "page", "keyword.declaration");
expect(app, "at", "keyword.other.clause");
expect(app, "// note", "comment.line");
expect(app, "slot", "entity.name.tag");

const net = 'server "https://api.example.com"\n  header "Authorization" "Bearer {token}"\naction share() {\n    send NewPost { text: draft } to "/data/posts" as "PATCH" then shared else failed\n    send to "/x"\n        then shared\n    to = 1\n}\n  input "Password" bind password secret';
expect(net, "server", "keyword.declaration");
expect(net, "header", "support.type.property-name");
expect(net, "send", "keyword.control");
expect(net, "to", "keyword.control", { line: 3 });
expect(net, "as", "keyword.control");
expect(net, "then", "keyword.control");
expect(net, "shared", "entity.name.function", { line: 5 });
expect(net, "NewPost", "entity.name.type");
expect(net, "secret", "keyword.other.clause");
expect(net, "    to ", "keyword", { not: true, line: 6 });

const look = 'app "Studio"\n  layout sidebar\nderive open = deals.filter(d => !d.won).sortBy(d => -d.value)\npage Home at "/" icon "home"\n  icon "star" active on\n  button "Remove" round quiet icon "trash" do remove(c.id)\n  tabs "Show" bind tab\n    option "All"\n  table "Name" "Email"\n    line "{c.name}" "{c.email}"\ndialog "New" bind adding\nfn f() {\n    let line = table + icon\n}';
expect(look, "layout", "keyword.declaration");
expect(look, "=>", "keyword.operator");
expect(look, "sortBy", "entity.name.function");
expect(look, "Home", "entity.name.section");
expect(look, "/", "string.quoted", { line: 3 });
expect(look, "icon", "keyword.other.clause", { line: 3 });
expect(look, "home", "string.quoted");
expect(look, "icon", "entity.name.tag", { line: 4 });
expect(look, "round", "keyword.other.clause");
expect(look, "icon", "keyword.other.clause", { line: 5 });
expect(look, "tabs", "entity.name.tag");
expect(look, "table", "entity.name.tag", { line: 8 });
expect(look, "line", "entity.name.tag", { line: 9 });
expect(look, "dialog", "entity.name.tag");
// In code the same words are ordinary names.
expect(look, " line ", "entity.name.tag", { not: true, line: 12 });
expect(look, " table ", "entity.name.tag", { not: true, line: 12 });

const shared = 'app "Social"\n  theme midnight and light\n  layout sidebar\nimport "cards.bold"\nbase "dev"\n  one "client-1" only\ncollection posts of Post\n  read everyone\n  write members\n  photos\nshared feed from posts where kind == "post" mine take 30 oldest every 8 seconds\nevery 1 minute do clock = now()\nkey "n" do goto Home\npage Post(id: String) at "/post/{id}" icon "chat" quiet narrow\n  card goto Post(p.id) as "post-{p.id}"\n    button "Back" plain goto back\n    button "Gone" do remove p from posts\n    text "{p.text}" bright\n  chart "Plays" bars\n    point "Mon" "12" at 12\n  progress "Goal" at part of whole\n  photo "Add" bind picture round\n  menu "More" icon "more"\n  skeleton 3\naction go(p: Post) {\n    if p.done { remove p from posts } else { add Post { text: "x" } to posts }\n    change p in posts\n    more feed\n    toast "Deleted" "Undo" do restore(p)\n    goto back\n    let more = add + change\n}';
expect(shared, "and", "keyword.other.clause");
expect(shared, "light", "constant.other.theme");
expect(shared, "sidebar", "constant.other.layout");
expect(shared, "import", "keyword.control.import");
expect(shared, "base", "keyword.declaration");
expect(shared, "one", "keyword.declaration");
expect(shared, "only", "keyword.other.clause");
expect(shared, "collection", "keyword.declaration");
expect(shared, "of", "keyword.other.clause", { line: 6 });
expect(shared, "everyone", "constant.language");
expect(shared, "photos", "support.type.property-name");
for (const w of ["from", "where", "mine", "take", "oldest", "every", "seconds"]) expect(shared, w, "keyword.other.clause", { line: 10 });
expect(shared, "minute", "keyword.other.clause");
expect(shared, "key", "keyword.declaration");
expect(shared, "goto", "keyword.control", { line: 12 });
expect(shared, "Post", "entity.name.section", { line: 13 });
expect(shared, "narrow", "keyword.other.clause");
expect(shared, "String", "support.type");
expect(shared, "as", "keyword.other.clause", { line: 14 });
expect(shared, "plain", "keyword.other.clause");
expect(shared, "back", "constant.language");
expect(shared, "remove", "keyword.control");
expect(shared, "from", "keyword.control", { line: 16 });
expect(shared, "bright", "keyword.other.clause");
for (const w of ["chart", "point", "progress", "photo", "menu", "skeleton"]) expect(shared, w, "entity.name.tag");
expect(shared, "bars", "keyword.other.clause");
const stage = 'app "Stage" "Films" icon "star" installable\npage Home at "/"\n  video "a.mp4" "A" poster "a.jpg" captions "a.vtt" auto loop\n  audio "a.mp3" "B"\n  gallery 4 reveal\n    image "a.jpg"\n  reached do more feed\nsearch "Search"\n  result "A" goto Home\n';
expect(stage, "app", "keyword.declaration");
for (const w of ["icon", "installable"]) expect(stage, w, "keyword.other.clause", { line: 0 });
for (const w of ["video", "audio", "gallery", "reached", "search", "result"]) expect(stage, w, "entity.name.tag");
for (const w of ["poster", "captions", "auto", "loop", "reveal"]) expect(stage, w, "keyword.other.clause");
expect(shared, "to", "keyword.control", { line: 25 });
expect(shared, "in", "keyword.control", { line: 26 });
expect(shared, "more", "keyword.control", { line: 27 });
expect(shared, "toast", "keyword.control");
expect(shared, " more ", "keyword.control", { not: true, line: 30 });

// Every real example goes through without leaving a string or a hole open.
const root = join(here, "../..");
let files = 0;
for (const dir of ["bld/examples", "bld/tests/programs", "bold-web/examples", "bold-web/test", "bold-web/workspace"]) {
  for (const f of readdirSync(join(root, dir), { recursive: true }).filter(f => f.endsWith(".bold"))) {
    const all = scopes(readFileSync(join(root, dir, f), "utf8"));
    const lastLine = all.at(-1);
    assert.ok(!lastLine[2].includes("string.quoted") || lastLine[1].trim() !== "", `${f} ends inside a string`);
    files++;
  }
}
console.log(`ok   grammar (${files} example files tokenized)`);
