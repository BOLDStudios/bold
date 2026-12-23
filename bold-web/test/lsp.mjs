// Talks to `bld lsp` the way an editor does.
//   node bold-web/test/lsp.mjs
import { spawn } from "node:child_process";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";

const here = dirname(fileURLToPath(import.meta.url));
const bld = process.env.BLD || join(here, "../../bld/target/release/bld");
const server = spawn(bld, ["lsp", "--stdio"], { stdio: ["pipe", "pipe", "inherit"] });

// Messages arrive as: headers, a blank line, then Content-Length bytes.
let buffer = Buffer.alloc(0);
const inbox = [], waiting = [];
server.stdout.on("data", chunk => {
  buffer = Buffer.concat([buffer, chunk]);
  for (;;) {
    const head = buffer.indexOf("\r\n\r\n");
    if (head < 0) return;
    const length = +/Content-Length: (\d+)/i.exec(buffer.subarray(0, head).toString())[1];
    if (buffer.length < head + 4 + length) return;
    const message = JSON.parse(buffer.subarray(head + 4, head + 4 + length).toString());
    buffer = buffer.subarray(head + 4 + length);
    waiting.length ? waiting.shift()(message) : inbox.push(message);
  }
});
const next = () => inbox.length ? Promise.resolve(inbox.shift()) : new Promise(r => waiting.push(r));
const send = message => {
  const body = JSON.stringify({ jsonrpc: "2.0", ...message });
  server.stdin.write(`Content-Length: ${Buffer.byteLength(body)}\r\n\r\n${body}`);
};
const lines = diagnostics => diagnostics.map(d => [d.range.start.line, d.range.start.character, d.range.end.character, d.message]);

send({ id: 1, method: "initialize", params: { capabilities: {} } });
const hello = await next();
assert.equal(hello.id, 1);
const can = hello.result.capabilities;
assert.equal(can.textDocumentSync, 1);
assert.ok(can.documentFormattingProvider && can.hoverProvider && can.completionProvider);
send({ method: "initialized", params: {} });

// An app with two mistakes. One line holds a character that counts as two.
const uri = "file:///tmp/app.bold";
const app = 'app "A"\n    theme gold\npage Home at "/"\n  headin "Hi"\n  text "😀 {nope}"\n';
const width = n => app.split("\n")[n].length;
send({ method: "textDocument/didOpen", params: { textDocument: { uri, languageId: "bold", version: 1, text: app } } });
let report = await next();
assert.equal(report.method, "textDocument/publishDiagnostics");
assert.equal(report.params.uri, uri);
assert.deepEqual(lines(report.params.diagnostics), [
  [3, 2, width(3), "there is no element named headin. Did you mean heading?"],
  [4, 2, width(4), "unknown variable nope"],
]);

// Fixing the file clears the problems.
const fixed = app.replace("headin ", "heading ").replace(" {nope}", "");
send({ method: "textDocument/didChange", params: { textDocument: { uri, version: 2 }, contentChanges: [{ text: fixed }] } });
report = await next();
assert.deepEqual(report.params.diagnostics, []);

// Formatting returns one edit that covers the whole file.
send({ id: "fmt", method: "textDocument/formatting", params: { textDocument: { uri }, options: { tabSize: 2, insertSpaces: true } } });
const answer = await next();
assert.equal(answer.id, "fmt");
assert.deepEqual(answer.result.map(e => e.range), [{ start: { line: 0, character: 0 }, end: { line: 5, character: 0 } }]);
assert.equal(answer.result[0].newText, fixed.replace("    theme", "  theme"));

// A program (not an app) is checked too, and all its problems come at once.
const program = "file:///tmp/main.bold";
send({ method: "textDocument/didOpen", params: { textDocument: { uri: program, languageId: "bold", version: 1, text: 'import system\nfn main() {\n    let a: Int = "x"\n    system.print(b)\n}' } } });
report = await next();
assert.deepEqual(lines(report.params.diagnostics).map(l => l[3]), ["a is declared as Int but assigned a String", "unknown variable b. Did you mean a?"]);

// An app in two files on disk: each file shows its own problems, and offers
// what the other one defines.
const { mkdtempSync, writeFileSync } = await import("node:fs");
const { pathToFileURL } = await import("node:url");
const { tmpdir } = await import("node:os");
const dir = mkdtempSync(join(tmpdir(), "bold-lsp-"));
const main = 'app "A"\n\nimport "cards.bold"\n\nstate people = 2\n\npage Home at "/"\n  Hello("Ana")\n  \n  button "x" goto \n';
const part = 'component Hello(name: String)\n  text "Hi {nam}"\n';
writeFileSync(join(dir, "app.bold"), main.replace("  \n  button \"x\" goto \n", ""));
writeFileSync(join(dir, "cards.bold"), part);
const at = f => pathToFileURL(join(dir, f)).href;
send({ method: "textDocument/didOpen", params: { textDocument: { uri: at("cards.bold"), languageId: "bold", version: 1, text: part } } });
report = await next();
assert.equal(report.params.uri, at("cards.bold"));
assert.deepEqual(lines(report.params.diagnostics).map(l => [l[0], l[3]]), [[1, "unknown variable nam. Did you mean name?"]]);
send({ method: "textDocument/didOpen", params: { textDocument: { uri: at("app.bold"), languageId: "bold", version: 1, text: main } } });
do report = await next(); while (report.method !== "textDocument/publishDiagnostics" || report.params.uri !== at("app.bold"));
assert.deepEqual(lines(report.params.diagnostics).map(l => l[0]), [9]);
const ask = async (method, line, character) => {
  send({ id: "ask", method: "textDocument/" + method, params: { textDocument: { uri: at("app.bold") }, position: { line, character } } });
  let reply;
  do reply = await next(); while (reply.id !== "ask");
  return reply.result;
};
const offered = async (line, character) => (await ask("completion", line, character)).map(o => o.label);
let words = await offered(8, 2);
assert.ok(["card", "chart", "Hello"].every(w => words.includes(w)), String(words));
assert.deepEqual(await offered(9, 18), ["Home", "back"]);
words = await offered(0, 0);
assert.ok(["page", "collection", "import"].every(w => words.includes(w)));
assert.match((await ask("hover", 6, 2)).contents.value, /^page /);
assert.match((await ask("hover", 7, 4)).contents.value, /component Hello\(name: String\)/);
assert.equal(await ask("hover", 1, 0), null);
for (const f of ["app.bold", "cards.bold"]) send({ method: "textDocument/didClose", params: { textDocument: { uri: at(f) } } });
send({ id: "quiet", method: "nothing/like/this", params: {} });
do report = await next(); while (report.id !== "quiet");

// Unknown requests get an answer, odd input is survived, and closing clears.
send({ id: 7, method: "textDocument/rename", params: {} });
assert.equal((await next()).error.code, -32601);
server.stdin.write("Content-Length: 9\r\n\r\nnot json!");
send({ method: "textDocument/didClose", params: { textDocument: { uri: program } } });
assert.deepEqual((await next()).params, { uri: program, diagnostics: [] });

send({ id: 9, method: "shutdown" });
assert.equal((await next()).result, null);
send({ method: "exit" });
const code = await new Promise(r => server.on("exit", r));
assert.equal(code, 0);
console.log("ok   language server");
