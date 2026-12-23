// Starts `bld dev` for real and uses it as a person would: the page reloads
// on save, and the shared wall example posts to the built-in data server.
//   npm i playwright && node bold-web/test/dev.mjs
import { spawn } from "node:child_process";
import { copyFileSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";

const { chromium } = await import(process.env.PLAYWRIGHT || "playwright").then(m => m.default ?? m);
const here = dirname(fileURLToPath(import.meta.url));
const bld = process.env.BLD || join(here, "../../bld/target/release/bld");
const dir = mkdtempSync(join(tmpdir(), "bold-dev-"));
const app = join(dir, "wall.bold");
copyFileSync(join(here, "../examples/wall.bold"), app);

const port = await new Promise(done => { const s = createServer().listen(0, () => { const p = s.address().port; s.close(() => done(p)); }); });
const server = spawn(bld, ["dev", app, String(port)]);
await new Promise(ready => server.stdout.on("data", d => String(d).includes("is live at") && ready()));
const site = `http://localhost:${port}/`;

const browser = await chromium.launch({ executablePath: process.env.CHROME || undefined });
const visitor = async () => {
  const page = await (await browser.newContext()).newPage();
  const errors = [];
  page.on("pageerror", e => errors.push(e.message));
  await page.goto(site);
  const shows = async (...texts) => {
    for (let i = 0; ; i++) {
      // The page may be in the middle of reloading: then look again.
      const text = await page.evaluate(() => document.body.innerText).catch(() => ""), missing = texts.find(t => !text.includes(t));
      if (missing === undefined) return;
      if (i === 160) assert.fail(`missing "${missing}" in:\n${text}`);
      await page.waitForTimeout(25);
    }
  };
  return { page, errors, shows };
};

try {
  const ana = await visitor();
  await ana.shows("Nothing here yet. Be the first.");
  await ana.page.getByLabel("Your name").fill("Ana Lee");
  await ana.page.getByLabel("What can we pray for?").fill("For the launch <b>today</b>");
  await ana.page.getByRole("button", { name: "Share" }).click();
  await ana.shows("AL", "For the launch <b>today</b>", "Praying (0)");
  assert.equal(await ana.page.getByLabel("What can we pray for?").inputValue(), "");
  console.log("ok   a post is sent to the server and comes back with its id");

  // Someone else, in another browser, sees it and joins in.
  const ben = await visitor();
  await ben.shows("Ana Lee", "For the launch <b>today</b>");
  await ben.page.getByRole("button", { name: "Praying (0)" }).click();
  await ben.shows("Praying (1)");
  await ana.page.reload();
  await ana.shows("Praying (1)");
  console.log("ok   another visitor sees it, and changes reach the server");

  const kept = JSON.parse(readFileSync(join(dir, "wall.data.json"), "utf8"));
  assert.deepEqual(kept, { requests: [{ name: "Ana Lee", text: "For the launch <b>today</b>", praying: 1, id: 1 }] });
  await ana.page.getByRole("button", { name: "Remove" }).click();
  await ana.shows("Nothing here yet. Be the first.");
  await ben.page.reload();
  await ben.shows("Nothing here yet. Be the first.");
  console.log("ok   the data is kept in a file beside the app, and removing works");

  const ask = (method, path, body) => ana.page.evaluate(async ([method, path, body]) => {
    const answer = await fetch(path, { method, body });
    return [answer.status, await answer.json()];
  }, [method, path, body]);
  assert.deepEqual(await ask("GET", "/data/requests/99"), [404, { message: "there is nothing in requests with id 99" }]);
  assert.equal((await ask("POST", "/data/requests", "[1]"))[0], 400);
  assert.deepEqual(await ask("POST", "/data/notes", '{"id":"mine","text":"a"}'), [201, { id: 1, text: "a" }]);
  assert.deepEqual(await ask("PUT", "/data/notes/1", '{"done":true}'), [200, { done: true, id: 1 }]);
  assert.equal((await ask("DELETE", "/data/notes"))[0], 405);
  assert.equal((await ask("GET", "/data/bad name"))[0], 400);
  console.log("ok   the data server refuses what it should");

  // Saving the file reloads the page, a mistake shows what to fix, and fixing it recovers.
  const source = readFileSync(app, "utf8");
  writeFileSync(app, source.replace('title "Prayer Wall"', 'title "Changed live"'));
  await ana.shows("Changed live");
  writeFileSync(app, source.replace("  hero", "  heroo"));
  await ana.shows("Fix to continue", "there is no element named heroo. Did you mean hero?");
  writeFileSync(app, source);
  await ana.shows("Prayer Wall");
  assert.deepEqual([...ana.errors, ...ben.errors], []);
  console.log("ok   the page follows the file as it is saved");
} finally {
  await browser.close();
  server.kill();
}
