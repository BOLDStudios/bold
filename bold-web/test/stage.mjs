// Films, songs, pictures, search, sheets, and apps that install and open
// without a connection, in a real browser.
//   npm i playwright && node bold-web/test/stage.mjs
// Set BLD to use a different compiler binary, CHROME for a browser path.
import { execFileSync, spawn } from "node:child_process";
import { cpSync, existsSync, mkdtempSync, readFileSync, statSync, writeFileSync, createReadStream } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";

const { chromium } = await import(process.env.PLAYWRIGHT || "playwright").then(m => m.default ?? m);
const here = dirname(fileURLToPath(import.meta.url));
const bld = process.env.BLD || join(here, "../../bld/target/release/bld");
const browser = await chromium.launch({ executablePath: process.env.CHROME || undefined, args: ["--autoplay-policy=no-user-gesture-required"] });
let passed = 0;

const TYPES = { ".html": "text/html", ".js": "text/javascript", ".png": "image/png", ".jpg": "image/jpeg", ".webm": "video/webm", ".ogg": "audio/ogg", ".vtt": "text/vtt", ".json": "application/json", ".webmanifest": "application/manifest+json" };
/// A folder served as a site is, with the pieces of a file that players ask for.
async function site() {
  const dir = mkdtempSync(join(tmpdir(), "bold-stage-"));
  cpSync(join(here, "stage"), dir, { recursive: true });
  const state = { dir, news: '[{"id":9,"name":"Doors at eight","kind":"News"}]', trouble: 0, asked: [] };
  const server = createServer((request, answer) => {
    const path = request.url.split("?")[0], file = join(dir, path.endsWith("/") ? path + "index.html" : path);
    state.asked.push(path);
    if (state.trouble) return answer.writeHead(state.trouble).end();
    if (path === "/news.json") return answer.writeHead(200, { "content-type": "application/json" }).end(state.news);
    if (!existsSync(file)) return answer.writeHead(404).end();
    const size = statSync(file).size, part = /bytes=(\d+)-(\d*)/.exec(request.headers.range || "");
    const head = { "content-type": TYPES[extname(file)] || "text/plain", "accept-ranges": "bytes" };
    if (!part) return answer.writeHead(200, { ...head, "content-length": size }).end(readFileSync(file));
    const from = +part[1], to = part[2] ? +part[2] : size - 1;
    answer.writeHead(206, { ...head, "content-range": `bytes ${from}-${to}/${size}`, "content-length": to - from + 1 });
    createReadStream(file, { start: from, end: to }).pipe(answer);
  }).listen(0, "127.0.0.1");
  await new Promise(ready => server.once("listening", ready));
  return Object.assign(state, {
    url: `http://127.0.0.1:${server.address().port}/`,
    build(source) {
      if (source) writeFileSync(join(dir, "stage.bold"), source);
      return execFileSync(bld, ["build", join(dir, "stage.bold"), dir]).toString();
    },
    stop: () => new Promise(done => { server.closeAllConnections(); server.close(done); }),
    start: port => new Promise(ready => server.listen(port, "127.0.0.1", ready)),
  });
}
const s = await site();
s.build();

async function open(address = "", settings = {}) {
  const context = await browser.newContext({ serviceWorkers: "block", viewport: { width: 1100, height: 800 }, ...settings });
  const page = await context.newPage();
  page.errors = [];
  page.on("pageerror", e => page.errors.push(e.message));
  await page.goto(s.url + address);
  return page;
}
async function until(what, check, page) {
  for (let i = 0; ; i++) {
    try { return await check(); } catch (e) { if (i === 120) { e.message = `${what}: ${e.message}`; throw e; } }
    await (page || (await browser.contexts()[0].pages())[0]).waitForTimeout(50);
  }
}
async function test(name, run) {
  await run();
  passed++;
  console.log("ok   " + name);
}
const media = (page, n) => page.evaluate(n => { const m = document.querySelectorAll("video,audio")[n]; return { playing: !m.paused, at: m.currentTime, muted: m.muted, volume: m.volume }; }, n);
const plays = (page, n, yes) => until(`player ${n} ${yes ? "plays" : "stops"}`, async () => assert.equal((await media(page, n)).playing, yes), page);

await test("a film: play, sound, captions and seeking, by hand and by keyboard", async () => {
  const page = await open(), film = page.getByRole("group", { name: "Opening night" });
  assert.equal(await page.evaluate(() => document.querySelector("video").preload), "none");
  await film.getByRole("button", { name: "Play Opening night" }).click();
  await plays(page, 0, true);
  await film.getByRole("button", { name: "Pause", exact: true }).waitFor();
  await film.getByRole("button", { name: "Captions" }).click();
  assert.equal(await film.getByRole("button", { name: "Captions" }).getAttribute("aria-pressed"), "true");
  await until("captions", async () => assert.deepEqual(await page.evaluate(() => { const t = document.querySelector("video").textTracks[0]; return [t.mode, t.cues[0].text, t.cues[0].line]; }), ["showing", "Every word of this was written in BOLD.", -3]), page);
  await film.locator("video").click();
  await plays(page, 0, false);
  const was = (await media(page, 0)).at;
  await page.keyboard.press("ArrowRight");
  await until("seek", async () => assert.ok((await media(page, 0)).at >= was + 4.9), page);
  await page.keyboard.press("Space");
  await plays(page, 0, true);
  await page.keyboard.press("m");
  assert.equal((await media(page, 0)).muted, true);
  await film.getByRole("button", { name: "Turn sound on" }).waitFor();
  await page.keyboard.press("k");
  await plays(page, 0, false);
  const line = film.getByRole("slider", { name: "Position" });
  await line.focus();
  await page.keyboard.press("Home");
  await until("start", async () => assert.equal((await media(page, 0)).at, 0), page);
  assert.match(await line.getAttribute("aria-valuetext"), /^0:00 of 0:12$/);
  assert.deepEqual(page.errors, []);
  await page.context().close();
});

await test("one thing with sound plays at a time", async () => {
  const page = await open(), song = page.getByRole("group", { name: "Take a Breath" });
  await page.getByRole("button", { name: "Play Opening night" }).click();
  await plays(page, 0, true);
  await song.getByRole("button", { name: "Play" }).click();
  await plays(page, 1, true);
  await plays(page, 0, false);
  assert.match(await song.innerText(), /Take a Breath\s+Brett Raio/);
  assert.deepEqual(await page.evaluate(() => [navigator.mediaSession.metadata.title, navigator.mediaSession.metadata.artist]), ["Take a Breath", "Brett Raio"]);
  await page.context().close();
});

await test("a song goes on in a small bar while you look around", async () => {
  const page = await open(), song = page.getByRole("group", { name: "Take a Breath" }), bar = page.getByRole("group", { name: "Now playing" });
  await song.getByRole("button", { name: "Play" }).click();
  await plays(page, 1, true);
  assert.equal(await bar.isVisible(), false);
  await page.locator(".b-nav").getByText("Long").click();
  await bar.waitFor();
  await plays(page, 1, true);
  assert.match(await bar.innerText(), /Take a Breath/);
  await bar.getByRole("button", { name: "Pause" }).click();
  await plays(page, 1, false);
  await bar.getByRole("button", { name: "Play" }).click();
  await plays(page, 1, true);
  await page.locator(".b-nav").getByText("Home").click();
  await song.scrollIntoViewIfNeeded();
  await bar.waitFor({ state: "hidden" });
  await page.locator(".b-nav").getByText("Films").click();
  await bar.getByRole("button", { name: "Stop" }).click();
  await plays(page, 1, false);
  assert.equal(await bar.isVisible(), false);
  assert.deepEqual(page.errors, []);
  await page.context().close();
});

await test("a film that plays by itself: silent, in view, and never against the person", async () => {
  const page = await open("#/films"), on = page.getByRole("group", { name: "By itself" });
  const now = () => page.evaluate(() => { const m = document.querySelector("#page-films video"); return { playing: !m.paused, muted: m.muted, loop: m.loop }; });
  const is = want => until(JSON.stringify(want), async () => assert.deepEqual({ ...(await now()), loop: true }, { loop: true, muted: true, ...want }), page);
  await is({ playing: true });
  await page.locator(".b-nav").getByText("Home").click();
  await is({ playing: false });
  await page.locator(".b-nav").getByText("Films").click();
  await is({ playing: true });
  await on.locator("video").hover();
  await on.getByRole("button", { name: "Pause", exact: true }).click();
  await is({ playing: false });
  await page.setViewportSize({ width: 1100, height: 120 });
  await page.evaluate(() => scrollTo(0, 9999));
  await page.waitForTimeout(150);
  await page.setViewportSize({ width: 1100, height: 800 });
  await page.evaluate(() => scrollTo(0, 0));
  await page.waitForTimeout(400);
  await is({ playing: false });
  await page.getByRole("group", { name: "One that is gone" }).getByText("This video could not be played.").waitFor();
  await page.context().close();
  const calm = await open("#/films", { reducedMotion: "reduce" });
  await calm.waitForTimeout(500);
  assert.equal(await calm.evaluate(() => document.querySelector("#page-films video").paused), true);
  await calm.context().close();
});

await test("a gallery lays itself out, fills the screen, and gives the keyboard back", async () => {
  const page = await open(), g = page.locator("#page-home .b-gallery"), big = page.locator(".b-light");
  assert.equal(await g.locator("button:visible").count(), 4);
  assert.equal(await g.locator("button").nth(3).getAttribute("data-more"), "+2");
  await g.getByRole("button", { name: "Picture 2" }).click();
  await big.getByText("2 of 6").waitFor();
  assert.equal(await big.locator("img").getAttribute("alt"), "Picture 2");
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowLeft");
  await big.getByText("6 of 6").waitFor();
  await big.getByRole("button", { name: "Next picture" }).click();
  await big.getByText("1 of 6").waitFor();
  await page.keyboard.press("Escape");
  await big.waitFor({ state: "hidden" });
  await until("the keyboard is where the picture is", async () => assert.equal(await page.evaluate(() => document.activeElement.querySelector("img")?.alt), "Picture 1"), page);
  await page.getByRole("button", { name: "Fewer pictures" }).click();
  await until("three", async () => assert.deepEqual([await g.locator("button:visible").count(), await g.getAttribute("data-n"), await g.locator("[data-more]").count()], [3, "3", 0]), page);
  assert.equal(await page.evaluate(() => document.querySelectorAll("[style*=view-transition]").length), 0);
  await page.locator(".b-nav").getByText("Songs").click();
  await page.locator("#page-songs .b-gallery button").click();
  await big.waitFor();
  assert.equal(await big.getByRole("button", { name: "Next picture" }).isVisible(), false);
  await big.getByRole("button", { name: "Close" }).click();
  await big.waitFor({ state: "hidden" });
  assert.deepEqual(page.errors, []);
  await page.context().close();
});

await test("search finds pages and data as you type, and opens what you choose", async () => {
  const page = await open(), field = page.getByRole("combobox", { name: "Search shows and pages" }), rows = page.locator(".b-result:visible");
  const names = () => page.evaluate(() => [...document.querySelectorAll(".b-result:not([hidden]) b")].sort((a, b) => a.closest(".b-result").style.order - b.closest(".b-result").style.order).map(b => b.textContent));
  await page.keyboard.press("Control+k");
  await field.waitFor();
  assert.deepEqual(await names(), ["Home", "Films", "Long", "Songs", "Opening night", "Café song", "Plan a night"]);
  await page.keyboard.type("cafe");
  assert.deepEqual(await names(), ["Café song"]);
  await page.keyboard.press("Enter");
  await until("chosen", async () => assert.match(await page.locator("#page-home").innerText(), /Last: Chose Café song/), page);
  assert.equal(await field.isVisible(), false);
  await page.getByRole("button", { name: "Another show" }).click();
  await page.locator(".b-brand").getByRole("button", { name: "Search" }).click();
  await page.keyboard.type("ni");
  assert.deepEqual(await names(), ["Night two", "Opening night", "Plan a night"]);
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("ArrowUp");
  assert.equal(await page.evaluate(() => document.getElementById(document.activeElement.getAttribute("aria-activedescendant")).textContent), "Plan a nightOpen the planner");
  await page.keyboard.press("Enter");
  await page.getByRole("dialog", { name: "Plan a night" }).waitFor();
  await page.keyboard.press("Control+k");
  assert.equal(await field.isVisible(), false);
  await page.keyboard.press("Escape");
  await page.getByRole("dialog", { name: "Plan a night" }).waitFor({ state: "hidden" });
  await page.keyboard.press("Control+k");
  await page.keyboard.type("films");
  await rows.first().click();
  await page.locator("#page-films").waitFor();
  await page.keyboard.press("Control+k");
  await page.keyboard.type("zzz");
  await page.getByText("Nothing found").waitFor();
  await page.keyboard.press("Enter");
  await page.keyboard.press("Escape");
  assert.equal(await field.isVisible(), false);
  assert.deepEqual(page.errors, []);
  await page.context().close();
});

await test("cards come into view once, and a feed grows as you reach its end", async () => {
  const page = await open("#/long"), card = page.locator(".b-card", { hasText: "Comes into view" });
  assert.equal(await card.evaluate(e => getComputedStyle(e).opacity), "0");
  assert.equal(await page.locator("#page-long .b-card").count(), 3);
  await card.scrollIntoViewIfNeeded();
  await until("seen", async () => assert.equal(await card.evaluate(e => getComputedStyle(e).opacity), "1"), page);
  await until("tidy", async () => assert.equal(await card.getAttribute("class"), "b-card"), page);
  for (let i = 0; i < 14; i++) { await page.mouse.wheel(0, 700); await page.waitForTimeout(60); }
  await until("grown", async () => assert.ok(await page.locator("#page-long .b-card").count() > 5), page);
  await page.context().close();
  const calm = await open("#/long", { reducedMotion: "reduce" });
  assert.equal(await calm.locator(".b-card", { hasText: "Comes into view" }).evaluate(e => getComputedStyle(e).opacity), "1");
  await calm.context().close();
});

await test("on a phone a dialog is a sheet that a finger can pull down", async () => {
  const page = await open("", { viewport: { width: 390, height: 760 }, hasTouch: true }), sheet = page.getByRole("dialog", { name: "Plan a night" });
  const box = () => sheet.boundingBox();
  await page.getByRole("button", { name: "Plan", exact: true }).click();
  await until("at the bottom", async () => { const b = await box(); assert.ok(Math.abs(b.y + b.height - 760) < 1 && b.width === 390, JSON.stringify(b)); }, page);
  const b = await box(), pull = async (far, wait) => {
    await page.mouse.move(195, b.y + 30);
    await page.mouse.down();
    await page.mouse.move(195, b.y + 30 + far, { steps: 5 });
    await page.waitForTimeout(wait);
    await page.mouse.up();
  };
  await pull(40, 200);
  await until("back up", async () => assert.ok(Math.abs((await box()).y - b.y) < 1), page);
  await pull(100, 200);
  await sheet.waitFor({ state: "hidden" });
  await until("state", async () => assert.match(await page.locator("#page-home").innerText(), /Planning: false/), page);
  await page.getByRole("button", { name: "Plan", exact: true }).click();
  await until("open again", async () => assert.ok(Math.abs((await box()).y - b.y) < 1), page);
  await pull(50, 0);
  await sheet.waitFor({ state: "hidden" });
  await page.getByRole("button", { name: "Plan", exact: true }).click();
  await sheet.getByLabel("Name of the night").fill("Friday");
  await sheet.getByRole("button", { name: "Save" }).click();
  await sheet.waitFor({ state: "hidden" });
  assert.deepEqual(page.errors, []);
  await page.context().close();
});

await test("the app offers to install itself only where it can", async () => {
  const page = await open(), offer = page.getByRole("button", { name: "Install BOLD Stage" });
  assert.equal(await offer.isVisible(), false);
  await page.evaluate(() => { const e = new Event("beforeinstallprompt"); e.prompt = async () => { window.asked = 1; }; dispatchEvent(e); });
  await offer.click();
  assert.equal(await page.evaluate(() => window.asked), 1);
  await offer.waitFor({ state: "hidden" });
  await page.context().close();
  const phone = await open("", { userAgent: "Mozilla/5.0 (iPhone; CPU iPhone OS 26_0 like Mac OS X) AppleWebKit/605.1.15 Version/26.0 Mobile/15E148 Safari/604.1" });
  await phone.getByRole("button", { name: "Install BOLD Stage" }).click();
  await phone.getByText("Tap Share, then Add to Home Screen.").waitFor();
  await phone.context().close();
});

await test("what is written beside the page is complete and correct", async () => {
  const about = JSON.parse(readFileSync(join(s.dir, "app.webmanifest"), "utf8"));
  // Without an id of its own, an app is told apart by its whole address, so
  // two on the same site stay two.
  assert.equal(about.id, undefined);
  assert.deepEqual([about.name, about.short_name, about.display, about.start_url, about.shortcuts.length], ["BOLD Stage", "BOLD Stage", "standalone", "./", 3]);
  const page = await open();
  for (const icon of [...about.icons, { src: "icon-apple.png", sizes: "180x180" }]) {
    const size = await page.evaluate(async src => { const i = new Image(); i.src = src; await i.decode(); return `${i.naturalWidth}x${i.naturalHeight}`; }, icon.src);
    assert.equal(size, icon.sizes);
  }
  const corner = src => page.evaluate(async src => { const i = new Image(); i.src = src; await i.decode(); const c = document.createElement("canvas"); c.width = c.height = 512; const x = c.getContext("2d"); x.drawImage(i, 0, 0); return x.getImageData(0, 0, 1, 1).data[3]; }, src);
  assert.deepEqual([await corner("icon-512.png"), await corner("icon-full.png")], [0, 255]);
  await page.context().close();
});

await test("it opens without a connection, and a newer build replaces the kept one", async () => {
  const context = await browser.newContext(), page = await context.newPage();
  await page.goto(s.url);
  await page.evaluate(() => caches.open("bold:another:pictures"));
  await page.evaluate(() => navigator.serviceWorker.ready);
  await until("control", async () => assert.ok(await page.evaluate(() => !!navigator.serviceWorker.controller)), page);
  await page.reload();
  await page.getByText("News: Doors at eight").waitFor();
  await page.locator("#page-home .b-gallery").scrollIntoViewIfNeeded();
  await page.waitForTimeout(300);
  const port = +new URL(s.url).port;
  await s.stop();
  await page.goto(s.url + "#/songs");
  await page.reload();
  await page.getByText("Inside a component").waitFor();
  await page.goto(s.url + "#/");
  await page.reload();
  await page.getByText("News: Doors at eight").waitFor();
  await page.locator("#page-home .b-gallery").scrollIntoViewIfNeeded();
  assert.ok(await page.evaluate(() => { const i = document.querySelector(".b-gallery img"); return i.complete && i.naturalWidth > 0; }), "a picture seen before is there too");
  await context.setOffline(true);
  await page.getByText("You're offline.").waitFor();
  await context.setOffline(false);
  await page.getByText("Back online.").waitFor();
  await s.start(port);
  s.trouble = 503;
  await page.reload();
  await page.getByText("Last: nothing yet").waitFor();
  s.trouble = 0;
  // A picture that changed at the same address: the kept one shows first, the
  // new one after that.
  cpSync(join(here, "stage/p1.jpg"), join(s.dir, "p4.jpg"));
  const size = file => statSync(join(here, "stage", file)).size, kept = () => page.evaluate(async () => (await (await (await caches.open("bold:bold-stage:pictures")).match(new URL("p4.jpg", location).href)).blob()).size);
  assert.equal(await kept(), size("p4.jpg"));
  await page.reload();
  await page.locator("#page-home .b-gallery").scrollIntoViewIfNeeded();
  await until("the new picture", async () => assert.equal(await kept(), size("p1.jpg")), page);
  const before = (await page.evaluate(() => caches.keys())).find(k => /stage:[0-9a-f]{16}$/.test(k));
  s.build(readFileSync(join(s.dir, "stage.bold"), "utf8").replace("Last: {last}", "Newest: {last}"));
  await page.reload();
  await page.getByText("Newest: nothing yet").waitFor();
  await until("one version kept", async () => {
    const all = await page.evaluate(() => caches.keys()), own = all.filter(k => /stage:[0-9a-f]{16}$/.test(k));
    assert.ok(own.length === 1 && own[0] !== before && all.includes("bold:another:pictures"), all.join(" "));
  }, page);
  await context.close();
});

await test("what a person last saw opens without a connection, and signing out clears it", async () => {
  const dir = join(s.dir, "members");
  execFileSync(bld, ["build", join(s.dir, "members.bold"), dir]);
  const context = await browser.newContext({ serviceWorkers: "block" }), page = await context.newPage();
  let on = true, notes = ["Bring the red coat"], lists = 0;
  const user = { id: "u1", display_name: "Ada", email: "ada@example.com", email_confirmed: true };
  await context.route(/^https:/, async route => {
    if (!on) return route.abort("internetdisconnected");
    const { op } = JSON.parse(route.request().postData());
    const session = { access_token: "a", refresh_token: "r", expires_at: new Date(Date.now() + 36e5).toISOString() };
    const records = notes.map((body, i) => ({ id: "n" + i, owner_id: "u1", created_at: "2026-12-23T10:00:00Z", updated_at: "2026-12-23T10:00:00Z", data: { body } }));
    if (op === "data.list") { lists++; await new Promise(r => setTimeout(r, 400)); }
    await route.fulfill({ json: op === "data.list" ? { records, total: records.length } : op === "auth.signin" ? { session, user } : { ok: true } });
  });
  const text = () => page.evaluate(() => document.querySelector("main").innerText);
  const has = (words, yes = true) => until(words, async () => assert.equal((await text()).includes(words), yes, await text()), page);
  await page.goto(s.url + "members/");
  await page.getByLabel("Email").fill("ada@example.com");
  await page.getByLabel("Password").fill("not a real one");
  await page.getByRole("button", { name: "Sign in" }).click();
  await has("Note: Bring the red coat");
  // Next time it is there at once, before the server has answered.
  notes = ["Bring the blue coat"];
  const asked = lists;
  await page.reload();
  assert.match(await text(), /Note: Bring the red coat/);
  assert.equal(await page.locator(".b-skeleton").count(), 0);
  await has("Note: Bring the blue coat");
  assert.ok(lists > asked);
  // Without a connection it stays.
  on = false;
  await page.reload();
  await page.waitForTimeout(500);
  assert.match(await text(), /Hello Ada[^]*Note: Bring the blue coat/);
  on = true;
  await page.getByRole("button", { name: "Sign out" }).click();
  await has("Note:", false);
  assert.deepEqual(await page.evaluate(() => Object.entries(localStorage).filter(([k, v]) => /coat|Ada/.test(k + v)).map(e => e[0])), []);
  await page.reload();
  await has("Note:", false);
  await context.close();
});

await test("trying an app out keeps nothing", async () => {
  const port = 4900 + Math.floor(Math.random() * 90), dev = spawn(bld, ["dev", join(s.dir, "stage.bold"), String(port)], { stdio: "ignore" });
  try {
    let page = "";
    for (let i = 0; i < 60 && !page; i++) {
      page = await fetch(`http://127.0.0.1:${port}/`).then(a => a.text(), () => "");
      await new Promise(r => setTimeout(r, 50));
    }
    assert.match(page, /BOLD Stage/);
    const published = readFileSync(join(s.dir, "index.html"), "utf8");
    for (const word of ["serviceWorker", 'rel="manifest"', "$held"]) assert.deepEqual([page.includes(word), published.includes(word)], [false, true], word);
  } finally {
    dev.kill();
  }
});

await browser.close();
await s.stop();
console.log(`${passed} stage tests passed`);
