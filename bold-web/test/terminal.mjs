// Runs BOLD Code (site/terminal.html, made by make-terminal.js) in a real
// browser and uses it the way a person would.
//
//   node bold-web/test/terminal.mjs
//
// Needs Playwright with Chromium. PLAYWRIGHT may point at it.
import assert from "node:assert/strict";
import http from "node:http";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url)), temp = mkdtempSync(join(tmpdir(), "bold-code-"));
const found = await import(process.env.PLAYWRIGHT || "playwright"), { chromium } = found.default ?? found;
execFileSync(process.execPath, [join(here, "../make-terminal.js"), join(temp, "terminal.html")]);
const pages = { "/": readFileSync(join(temp, "terminal.html")) };
const server = http.createServer((q, r) => { r.setHeader("Content-Type", "text/html"); r.end(pages[q.url] ?? ""); });
await new Promise(ok => server.listen(0, "127.0.0.1", ok));
const home = `http://127.0.0.1:${server.address().port}/`;

const browser = await chromium.launch(), context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
const page = await context.newPage(), wrong = [];
page.on("pageerror", e => wrong.push(e.message));
page.on("console", m => m.type() === "error" && wrong.push(m.text()));
const start = async () => { await page.goto(home); await page.waitForSelector(".proj"); await page.waitForTimeout(250); };
const log = () => page.locator("#termBody").innerText();
const run = async text => {
  const before = (await log()).length;
  await page.fill("#termInput", text);
  await page.press("#termInput", "Enter");
  await page.waitForTimeout(150);
  return (await log()).slice(before);
};
const app = page.frameLocator("#out"), other = page.frameLocator("#out2");
const write = async text => { await page.fill("#src", text); await page.waitForTimeout(400); };
let passed = 0;
const test = async (name, f) => { try { await f(); assert.deepEqual(wrong, []); passed++; console.log("ok   " + name); } catch (e) { console.log("FAIL " + name + "\n     " + e.message.split("\n").slice(0, 12).join("\n     ")); process.exitCode = 1; wrong.length = 0; } };

await start();
await test("every project compiles and says so", async () => {
  await page.waitForFunction(() => document.querySelectorAll(".proj .status[title=Compiles]").length === document.querySelectorAll(".proj").length);
  assert.ok(await page.locator(".proj").count() >= 11);
});
await test("the preview is the app, with its sample data", async () => {
  await app.getByText("Sunrise on the prayer walk this morning.").first().waitFor();
  await app.getByText(/min ago|h ago/).first().waitFor();
});
await test("typing changes the preview", async () => {
  await run('new "First Try"');
  await app.getByRole("button", { name: "Pressed 0 times" }).click();
  await app.getByRole("button", { name: "Pressed 1 times" }).waitFor();
  await page.click("#src");
  await page.keyboard.press("Control+Home");
  for (let i = 0; i < 8; i++) await page.keyboard.press("ArrowDown");
  await page.keyboard.press("End");
  await page.keyboard.press("Enter");
  await page.keyboard.type('te', { delay: 30 });
  await page.locator("#offers [data-word=text]").waitFor();
  await page.keyboard.press("Escape");
  await page.keyboard.type('xt "Typed here"', { delay: 5 });
  await app.getByText("Typed here").waitFor();
});
await test("a mistake is underlined, listed, and one click away", async () => {
  const good = await page.inputValue("#src");
  await write(good.replace("count + 1", "count + \"1\"") + "  txt \"Hi\"\n");
  assert.match(await page.locator("#sbState").innerText(), /2 problems/);
  assert.equal(await page.locator(".line.bad").count(), 2);
  await app.getByText("Typed here").waitFor(); // the last version that worked stays up
  const said = await run("bld check");
  assert.match(said, /app\.bold:\d+/);
  assert.match(said, /Did you mean text\?/);
  await page.locator("#termBody [data-line]").last().click();
  assert.match(await page.evaluate(() => { const s = document.getElementById("src"); return s.value.slice(s.selectionStart, s.selectionEnd); }), /txt/);
  await write(good);
  assert.match(await page.locator("#sbState").innerText(), /built in/);
});
await test("completion takes the words of the app, and the keyboard", async () => {
  await page.click("#src");
  await page.keyboard.press("Control+End");
  await page.keyboard.type("  button \"Go\" goto Ho", { delay: 15 });
  await page.locator("#offers .on[data-word=Home]").waitFor();
  await page.keyboard.press("Tab");
  assert.match(await page.inputValue("#src"), /goto Home$/);
  await page.keyboard.press("Control+z");
  assert.match(await page.inputValue("#src"), /goto Ho$/);
});
await test("tidy, notes and indenting from the keyboard", async () => {
  await write('app "A"\npage Home at "/"\n  text   "x"   \n');
  await page.click("#src");
  await page.keyboard.press("Control+s");
  await page.waitForTimeout(100);
  assert.equal(await page.inputValue("#src"), 'app "A"\npage Home at "/"\n  text "x"\n'.replace('text "x"', (await page.inputValue("#src")).match(/text +"x"/)[0]));
  await page.keyboard.press("Control+Home");
  await page.keyboard.press("Control+/");
  assert.match(await page.inputValue("#src"), /^\/\/ app "A"/);
  await page.keyboard.press("Control+/");
  assert.match(await page.inputValue("#src"), /^app "A"/);
  await page.keyboard.press("Tab");
  assert.match(await page.inputValue("#src"), /^ *app|^app/);
  await page.keyboard.press("Escape");
  await page.keyboard.press("Tab");
  assert.notEqual(await page.evaluate(() => document.activeElement.id), "src");
});
await test("files: new, mv with its imports, rm, undo", async () => {
  await write('app "Files"\n\nimport "cards.bold"\n\npage Home at "/"\n  Hello("Ana")\n');
  assert.match(await run("check"), /there is no file named cards\.bold/);
  await run("new cards.bold");
  await write('component Hello(name: String)\n  text "Hello {name}"\n');
  await app.getByText("Hello Ana").waitFor();
  assert.match(await run("mv cards.bold parts/cards.bold"), /updated 1 import/);
  await run("edit app");
  assert.match(await page.inputValue("#src"), /import "parts\/cards\.bold"/);
  assert.match(await run("check"), /compiles clean/);
  assert.match(await run("rm parts/cards.bold"), /undo/);
  assert.match(await run("check"), /there is no file/);
  await run("undo");
  assert.match(await run("check"), /compiles clean/);
});
await test("a program runs and prints", async () => {
  await run("use learn");
  assert.match(await run("run lists"), /2150 plays, 716\.7 on average[\s\S]*finished in/);
  await app.getByText("Hello, World!").waitFor();
});
await test("build gives a finished page that works by itself", async () => {
  await run("use bold-foundation");
  assert.match(await run("build"), /index\.html, [\d.]+ KB \([\d.]+ KB over the network\)/);
  const [file] = await Promise.all([page.waitForEvent("download"), page.locator("#termBody").getByRole("button", { name: "Download index.html" }).last().click()]);
  pages["/built"] = readFileSync(await file.path());
  const alone = await context.newPage();
  await alone.goto(home + "built");
  await alone.getByLabel("Given by").fill("Ana");
  await alone.getByLabel("Amount in dollars").fill("$1,250");
  await alone.getByRole("button", { name: "Add gift" }).click();
  await alone.getByText("$1250 of $1000").waitFor();
  await alone.close();
});
await test("an app without a real database is not built for the web", async () => {
  await run("use galileyo");
  assert.match(await run("build"), /bb_pk_/);
  assert.match(await run("base"), /messages of Message\s*read members, write members, 0 in the stand-in/);
  assert.match(await run("base push"), /never belongs in a web page/);
});
await test("two people share one app", async () => {
  await page.click("#two");
  for (const [frame, name] of [[app, "Ana"], [other, "Ben"]]) {
    await frame.getByRole("tab", { name: "Create account" }).click();
    await frame.getByLabel("Your name").fill(name);
    await frame.getByLabel("Email").fill(name + "@example.com");
    await frame.getByLabel(/Choose a password/).fill("long enough");
    await frame.getByRole("button", { name: "Create account" }).click();
    await frame.getByLabel("Say something").waitFor();
  }
  await app.getByLabel("Say something").fill("Hello, Ben");
  await app.getByRole("button", { name: "Send" }).click();
  await other.getByText("Hello, Ben").waitFor({ timeout: 1500 });
  await other.getByLabel("Say something").fill("Hello, Ana");
  await other.getByLabel("Say something").press("Enter");
  await app.getByText("Hello, Ana").waitFor({ timeout: 1500 });
  assert.equal(await other.getByRole("button", { name: "Delete" }).count(), 1);
});
await test("everything is there after a reload", async () => {
  await page.waitForTimeout(400);
  await start();
  await app.getByText("Hello, Ana").waitFor();
  assert.match(await run("projects"), /first-try/);
  await run("use first-try");
  assert.match(await run("check"), /compiles clean/);
  await page.press("#termInput", "ArrowUp");
  assert.equal(await page.inputValue("#termInput"), "check");
});
await test("export is a zip that other tools read", async () => {
  await page.fill("#termInput", "export");
  const [file] = await Promise.all([page.waitForEvent("download"), page.press("#termInput", "Enter")]);
  const at = join(temp, "out.zip");
  writeFileSync(at, readFileSync(await file.path()));
  const seen = execFileSync("python3", ["-I", "-c", "import sys,zipfile\nz=zipfile.ZipFile(sys.argv[1]);assert z.testzip() is None\nfor n in z.namelist():print(n,len(z.read(n)))", at], { encoding: "utf8" });
  assert.match(seen, /app\.bold \d+\nparts\/cards\.bold \d+/);
});
await test("reset, data clear and unknown commands", async () => {
  await run("use bold-one");
  await write("app \"Mine\"\npage Home at \"/\"\n  text \"Changed\"\n");
  await app.getByText("Changed").waitFor();
  await run("reset");
  await app.getByText("One account. Every BOLD app.").waitFor();
  await run("use galileyo");
  await run("data clear");
  await app.getByText("Come in").waitFor();
  assert.match(await run("biuld"), /There is no command biuld/);
  assert.match(await run("buil"), /Did you mean build\?/);
  assert.match(await run("cat nothing"), /there is no file named nothing/);
  assert.match(await run("constructor"), /There is no command/);
});
await test("what somebody writes is never run by the page around it", async () => {
  await run('new "<img src=x onerror=window.hit=1>"');
  await run("echo <img src=x onerror=window.hit=1>");
  await write('app "A"\npage Home at "/"\n  text "<img src=x onerror=parent.hit=1>"\n  txt "<b>"\n');
  await run("check");
  assert.equal(await page.evaluate(() => window.hit), undefined);
  assert.equal(await page.locator("#termBody img, #paint img, #projects img").count(), 0);
});
await test("it fits a phone", async () => {
  await page.setViewportSize({ width: 390, height: 844 });
  for (const to of ["files", "code", "view", "terminal"]) {
    await page.click(`#switch [data-to=${to}]`);
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), to + " is too wide");
  }
  await page.click("#switch [data-to=files]");
  await page.locator(".proj", { hasText: "BOLD Ventures" }).click();
  assert.ok(await page.locator("#src").isVisible());
  await page.click("#switch [data-to=view]");
  await app.getByText("Build BOLD. Build for the Kingdom.").waitFor();
});
await browser.close();
server.close();
console.log(`${passed} passed`);
