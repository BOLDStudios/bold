// Builds the Playground and uses it in a real browser.
//   node bold-web/test/playground.mjs      (PLAYWRIGHT may point at Playwright)
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const found = await import(process.env.PLAYWRIGHT || "playwright"), { chromium } = found.default ?? found;
execFileSync(process.execPath, [join(here, "../make-playground.js")]);
const browser = await chromium.launch(), page = await (await browser.newContext({ viewport: { width: 1500, height: 900 } })).newPage();
const wrong = [];
page.on("pageerror", e => wrong.push(e.message));
page.on("console", m => m.type() === "error" && wrong.push(m.text()));
await page.goto(pathToFileURL(join(here, "../../bold-playground.html")).href);
const status = () => page.locator("#status").innerText(), ready = () => page.waitForFunction(() => /built in|ran in/.test(document.getElementById("status").textContent));
await ready();
const app = page.frameLocator("#out"), other = page.frameLocator("#out2");

const names = await page.locator("#pick option").allInnerTexts();
assert.ok(names.length >= 11);
for (const name of names) {
  await page.selectOption("#pick", name);
  await ready();
  assert.equal(await page.locator("#problems button").count(), 0, name);
  console.log(`ok   ${name}: ${await status()}`);
}

// Two people in BOLD Social, on sample data.
await page.selectOption("#pick", names[0]);
await app.getByText("Sunrise on the prayer walk this morning.").first().waitFor();
await page.click("#two");
for (const [frame, name] of [[app, "Ana"], [other, "Ben"]]) {
  await frame.getByRole("link", { name: "You" }).click();
  await frame.getByRole("tab", { name: "Create account" }).click();
  await frame.getByLabel("Your name").fill(name);
  await frame.getByLabel("Email").fill(name + "@example.com");
  await frame.getByLabel(/Choose a password/).fill("long enough");
  await frame.getByRole("button", { name: "Create account" }).click();
  await frame.getByRole("heading", { name }).waitFor();
  await frame.getByRole("link", { name: "Home" }).click();
}
await app.getByLabel("What is God doing?").fill("Written by Ana");
await app.getByRole("button", { name: "Share" }).click();
const card = other.locator(".b-card", { hasText: "Written by Ana" });
await card.waitFor({ timeout: 2000 });
await card.getByRole("button", { name: "0" }).click();
await app.locator(".b-card", { hasText: "Written by Ana" }).getByRole("button", { name: "1" }).waitFor({ timeout: 2000 });
await card.getByRole("link", { name: "Reply" }).click();
await other.getByLabel("Write a reply").fill("Amen");
await other.getByLabel("Write a reply").press("Enter");
await other.getByText("Amen").waitFor();
console.log("ok   two people post, heart and reply");

// A change in one file, seen on the page both are on.
await page.getByRole("tab", { name: "cards.bold" }).click();
const cards = await page.inputValue("#src");
await page.fill("#src", cards.replace('button "Reply"', 'button "Answer"'));
await app.getByRole("link", { name: "Answer" }).first().waitFor();
await other.getByText("Amen").waitFor();
await page.fill("#src", cards.replace("PostCard(p: Post)", "PostCard(p: Pst)"));
await page.locator("#problems button", { hasText: "cards.bold, line" }).first().click();
assert.match(await page.evaluate(() => { const s = document.getElementById("src"); return s.value.slice(s.selectionStart, s.selectionEnd); }), /Pst/);
await page.fill("#src", cards);
await ready();
console.log("ok   files, and mistakes in the file they are in");

// The lessons teach what the compiler takes.
await page.getByText("Learn BOLD", { exact: true }).click();
const lessons = await page.locator("#learnView pre").allInnerTexts();
const whole = lessons.find(l => /^collection/m.test(l)), start = 'app "Lesson"\nstate draft = ""\n';
const { createRequire } = await import("node:module"), { compile } = createRequire(import.meta.url)("../bld-web.js");
const check = text => compile.call({ op: "build", main: "app.bold", files: { "app.bold": text } }).errors;
assert.equal(check(start + whole.replace(/\u00a0/g, " ")), undefined);
const one = lessons.find(l => l.startsWith("page Post")).split("\n\npage Home");
assert.equal(check('app "Lesson"\nstruct Post { id: String, text: String }\nstate posts: [Post] = []\npage Home' + one[1] + "\n" + one[0]), undefined);
console.log("ok   the lessons compile");
assert.deepEqual(wrong, []);
await browser.close();
