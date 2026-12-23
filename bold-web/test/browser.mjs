// Drives compiled apps in a real browser.
//   npm i playwright && node bold-web/test/browser.mjs
// Set BLD to use a different compiler binary, CHROME for a browser path.
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import assert from "node:assert/strict";

const { chromium } = await import(process.env.PLAYWRIGHT || "playwright").then(m => m.default ?? m);
const here = dirname(fileURLToPath(import.meta.url));
const bld = process.env.BLD || join(here, "../../bld/target/release/bld");
const browser = await chromium.launch({ executablePath: process.env.CHROME || undefined });
let passed = 0;

// Apps are served the way they are once published. Opened as files, Chromium
// now and then drops what a fresh profile has just saved when the page is
// reloaded at once, which made the saved-state tests fail about one run in ten.
const built = [];
const host = createServer((request, answer) => {
  const dir = built[+request.url.split("/")[1]];
  if (!dir) return answer.writeHead(404).end();
  answer.writeHead(200, { "content-type": "text/html; charset=utf-8" }).end(readFileSync(join(dir, "index.html")));
}).listen(0, "127.0.0.1");
await new Promise(ready => host.once("listening", ready));

async function open(file, server) {
  const dir = mkdtempSync(join(tmpdir(), "bold-"));
  execFileSync(bld, ["build", join(here, file), dir]);
  const page = await (await browser.newContext()).newPage();
  const errors = [];
  page.on("pageerror", e => errors.push(e.message));
  await page.context().route(/^https:/, server || (r => r.abort()));
  const url = `http://127.0.0.1:${host.address().port}/${built.push(dir) - 1}/`;
  await page.goto(url);
  const click = name => page.getByRole("button", { name, exact: true }).first().click();
  const main = () => page.evaluate(() => document.querySelector("main:not([hidden])").innerText);
  // Wait until the page shows all of these.
  const shows = async (...texts) => {
    for (let i = 0; ; i++) {
      const text = await main(), missing = texts.find(t => !text.includes(t));
      if (missing === undefined) return;
      if (i === 160) assert.fail(`missing "${missing}" in:\n${text}`);
      await page.waitForTimeout(25);
    }
  };
  return { page, errors, click, main, shows, url };
}
async function test(name, run) {
  await run();
  passed++;
  console.log("ok   " + name);
}

const { page, errors, click, main } = await open("features.bold");
// Page changes arrive as events, so give the text a moment to settle.
async function settle(check) {
  for (let i = 0; ; i++) {
    const text = await main();
    try { return check(text); } catch (e) { if (i === 40) throw e; }
    await page.waitForTimeout(25);
  }
}
const has = (...texts) => settle(t => texts.forEach(x => assert.ok(t.includes(x), `missing "${x}" in:\n${t}`)));
const lacks = (...texts) => settle(t => texts.forEach(x => assert.ok(!t.includes(x), `unexpected "${x}" in:\n${t}`)));

await test("first render", async () => {
  await has("Count 0", "twice 0, quad 0, price 2.5", "zero", "one", "at 0", "two", "at 1", "“hello”", "Ref 0".toUpperCase());
  await lacks("low", "High", "nested");
  assert.equal(await page.title(), "Feature & <Test>");
});
await test("state, derived values and branches", async () => {
  await click("Plus");
  await has("Count 1", "twice 2, quad 4", "low 1");
  await lacks("zero");
  await click("Plus");
  await has("low 2");
  await click("Bump");
  await has("Count 12", "High", "high 12", "twice 24, quad 48");
  await lacks("low");
  assert.equal(await page.locator(".b-text.b-on").count() > 0, true);
});
await test("an action reads fresh derived values after a write", async () => {
  await click("Check");
  await has("log 200/400", "Count 100");
});
await test("disabled follows its condition", async () => {
  const off = page.getByRole("button", { name: "Off" });
  assert.equal(await off.isDisabled(), false);
  await off.click();
  await has("Count 0", "zero");
  assert.equal(await off.isDisabled(), true);
});
await test("bind fills state both ways, including struct fields", async () => {
  await click("Bump");
  await page.getByLabel("Filter on").check();
  await page.getByLabel("Filter", { exact: true }).fill("<b>hi</b>");
  await has("nested <b>hi</b>");
  await page.getByLabel("Note").fill("line");
  await has("“line”");
});
await test("lists: add, reorder, edit in place, remove", async () => {
  // A row that was just removed fades out for a moment before it is gone.
  const items = () => page.locator("main:not([hidden]) li:not(.b-out) b").allInnerTexts();
  await click("Add");
  assert.deepEqual(await items(), ["one", "two", "t3"]);
  await page.locator("li:not(.b-out)").nth(0).evaluate(e => (e.mine = 1));
  await click("Reverse");
  assert.deepEqual(await items(), ["t3", "two", "one"]);
  assert.equal(await page.locator("li:not(.b-out)").nth(2).evaluate(e => e.mine), 1, "the same row should move, not be rebuilt");
  await click("Rotate");
  assert.deepEqual(await items(), ["two", "one", "t3"]);
  await has("at 0", "at 2", "finished 2 of 10");
  await page.locator("li:not(.b-out)").nth(1).getByRole("checkbox").check();
  await has("finished 1 of 10");
  await page.locator("li:not(.b-out)").nth(1).getByRole("button", { name: "Tag" }).click();
  await has("#a", "#x1");
  await page.locator("li:not(.b-out)").nth(0).getByRole("button", { name: "Drop" }).click();
  assert.deepEqual(await items(), ["one", "t3"]);
  await lacks("finished 2");
  await click("Plus");
  await has("finished 1 of 11");
});
await test("motion: what a person adds eases in, bulk loads do not", async () => {
  await page.waitForFunction(() => !document.querySelector(".b-in"));
  await click("Add");
  assert.equal(await page.locator("li.b-in").count(), 1);
  await page.waitForFunction(() => !document.querySelector(".b-in"));
  await page.locator("li:not(.b-out)").last().getByRole("button", { name: "Drop" }).click();
  // The row that left eases out, cannot be used meanwhile, and is then gone.
  assert.equal(await page.locator("li.b-out").evaluate(e => e.inert), true);
  await page.waitForFunction(() => !document.querySelector(".b-out"));
  await page.evaluate(() => (window.started = 0, addEventListener("animationstart", () => window.started++)));
  await click("Reverse");
  await click("Reverse");
  await page.waitForTimeout(100);
  assert.equal(await page.evaluate(() => window.started), 0, "moving rows must not replay their entrance");
});
await test("lists without a key", async () => {
  await click("Fill");
  await has("even 0", "even 2", "even 4");
  await lacks("even 1");
  await click("Empty");
  await lacks("even");
});
await test("a runtime error reports its line and leaves the page in step", async () => {
  await click("Crash");
  await has("Count 55");
  assert.match(errors.pop(), /BOLD runtime error \[line \d+\] there is no item 99: the list has 2 items/);
  await click("Plus");
  await has("Count 56", "twice 112");
});
await test("addresses: live, and never a script", async () => {
  const link = page.getByRole("link", { name: "Site 56" });
  assert.equal(await link.getAttribute("href"), "https://boldstudios.io/56");
  await click("Bad link");
  assert.equal(await link.getAttribute("href"), "#");
});
await test("pages", async () => {
  await page.getByRole("link", { name: "Go", exact: true }).click();
  await has("Second 56");
  await lacks("Count");
  await page.goBack();
  await has("Count 56");
});
await test("with reduced motion, rows leave at once", async () => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  await click("Add");
  await page.locator("li").last().getByRole("button", { name: "Drop" }).click();
  assert.equal(await page.locator(".b-out").count(), 0);
  await page.emulateMedia({ reducedMotion: "no-preference" });
});
await test("300 random list edits match a plain model", async () => {
  await page.reload();
  let model = [{ id: 1, done: false }, { id: 2, done: true }], next = 3, seed = 7;
  const rand = n => (seed = (seed * 48271) % 2147483647) % n;
  for (let step = 0; step < 300; step++) {
    const r = rand(10);
    const press = n => page.evaluate(n => [...document.querySelectorAll("main:not([hidden]) > .b-row button")].find(b => b.textContent === n).click(), n);
    if (r < 3 || model.length < 2) { await press("Add"); model.push({ id: next++, done: false }); }
    else if (r < 5) { await press("Reverse"); model.reverse(); }
    else if (r < 7) { await press("Rotate"); model.push(model.shift()); }
    else {
      const i = rand(model.length), what = r < 9 ? "Drop" : "check";
      await page.evaluate(([i, w]) => { const li = document.querySelectorAll("li:not(.b-out)")[i]; (w === "check" ? li.querySelector("input") : [...li.querySelectorAll("button")].find(b => b.textContent === w)).click(); }, [i, what]);
      if (what === "Drop") model.splice(i, 1); else model[i].done = !model[i].done;
    }
    const got = await page.evaluate(() => [...document.querySelectorAll("li:not(.b-out)")].map(li => {
      const t = li.querySelector("b").textContent;
      return [t === "one" ? 1 : t === "two" ? 2 : +t.slice(1), li.childNodes[1].textContent.trim(), li.querySelector("input").checked, li.classList.contains("b-on"), [...li.querySelectorAll("p")].some(p => p.textContent.startsWith("finished"))];
    }));
    assert.deepEqual(got, model.map((m, i) => [m.id, `at ${i}`, m.done, m.done, m.done]), `step ${step}`);
  }
});
assert.deepEqual(errors, []);

{
  const { page, click, main, errors } = await open("../examples/pipeline.bold");
  await test("example: pipeline", async () => {
    assert.match(await main(), /\$70,000[\s\S]*\$12,500/);
    await page.getByLabel("Deal name").fill("New one");
    assert.equal(await page.getByRole("button", { name: "Add deal" }).isDisabled(), true);
    await page.getByLabel("Value in dollars").fill("5000");
    await page.getByLabel("Value in dollars").press("Enter");
    assert.match(await main(), /\$75,000[\s\S]*\$12,500[\s\S]*4/);
    assert.equal(await page.getByLabel("Deal name").inputValue(), "");
    await click("Mark won");
    assert.match(await main(), /\$27,000[\s\S]*\$60,500/);
    await page.getByLabel("Search deals").fill("clinic");
    assert.equal(await page.locator(".b-card:not(.b-out)").count(), 1);
    await page.getByLabel("Search deals").fill("zzz");
    assert.match(await main(), /No deals match/);
    assert.deepEqual(errors, []);
  });
}
{
  // A pretend server: slow for "one", wrong shapes for "broken".
  const asked = [], auth = [];
  const cors = { "Access-Control-Allow-Origin": "*" };
  const calls = [];
  const { page, click, main, shows, errors, url } = await open("more.bold", async route => {
    const request = route.request(), address = new URL(request.url());
    if (address.pathname !== "/quotes") {
      // The account part of the pretend server.
      const sent = request.postData(), head = request.headers();
      calls.push([request.method(), address.pathname, head["content-type"] || "", head.authorization || "", head["x-name"] || "", sent]);
      if (address.pathname === "/login") {
        return JSON.parse(sent).password === "open"
          ? route.fulfill({ status: 200, headers: cors, contentType: "application/json", body: JSON.stringify({ token: "t-123", name: "Ana", plan: "pro" }) })
          : route.fulfill({ status: 401, headers: cors, contentType: "application/json", body: JSON.stringify({ error_description: "Invalid login credentials" }) });
      }
      return route.fulfill({ status: 204, headers: cors });
    }
    const topic = address.searchParams.get("topic");
    asked.push(topic);
    auth.push([request.headers().authorization, request.headers()["x-name"]]);
    await new Promise(r => setTimeout(r, topic === "one" ? 400 : 20));
    if (topic === "missing") return route.fulfill({ status: 404, headers: cors, body: "no" });
    const rows = topic === "broken"
      ? [{ id: 1, quote: "ok" }, { id: "2", quote: 5 }]
      : [{ id: 1, quote: "About " + topic, extra: true }, { id: 2, quote: "<b>second</b>" }];
    await route.fulfill({ status: 200, headers: cors, contentType: "application/json", body: JSON.stringify(rows) });
  });
  await test("load: shows loading, then typed data", async () => {
    assert.ok((await main()).includes("Loading..."));
    await shows("2 quotes", "About one", "<b>second</b>");
  });
  await test("load: follows its address, and only the newest answer counts", async () => {
    await click("Two & more");
    await shows("Loading...");
    await shows("About two & more");
    assert.equal(asked.at(-1), "two & more");
    await click("One");
    await click("Two & more");
    await page.waitForTimeout(550);
    await shows("About two & more");
  });
  await test("load: a wrong shape or a server error is reported, never shown", async () => {
    await click("Broken");
    await shows("Failed: the data did not match: [1].id should be a whole number");
    await click("Missing");
    await shows("Failed: the server answered 404");
    await click("Nothing");
    await shows("0 quotes");
    assert.equal(asked.includes(""), false);
  });
  await test("components, slots and the newer elements", async () => {
    await shows("Feed for Ana Lee", "BR", "Brett Raio", "2 likes", "First!", "#1");
    await page.getByLabel("Say something").fill("Hello");
    await page.getByLabel("Say something").press("Enter");
    await shows("AL", "Hello", "0 likes", "#2");
    await click("Like");
    await shows("3 likes");
    await page.getByLabel("Show").selectOption("Liked");
    await shows("First!");
    assert.equal((await main()).includes("Hello"), false);
    await page.getByLabel("Show").selectOption("All");
    await shows("Hello");
  });
  await test("saved state survives a reload and follows another tab", async () => {
    await page.getByLabel("Your name").fill("Zed Q");
    await page.reload();
    await shows("Feed for Zed Q", "Hello", "3 likes");
    const other = await page.context().newPage();
    await other.goto(url);
    await other.getByRole("button", { name: "Like" }).nth(1).click();
    await shows("1 likes");
    await other.close();
  });
  await test("saved data of the wrong shape is ignored", async () => {
    await page.evaluate(() => localStorage.setItem("bold:more:posts", '[{"id":"x"}]'));
    await page.reload();
    await shows("First!", "2 likes");
    assert.equal((await main()).includes("Hello"), false);
  });
  await test("send: a refusal comes back as a readable reason", async () => {
    await page.getByLabel("Email").fill("ana@example.com");
    assert.equal(await page.getByLabel("Password").getAttribute("type"), "password");
    await page.getByLabel("Password").fill("wrong");
    await click("Sign in");
    await shows("the server answered 401: Invalid login credentials");
    assert.deepEqual(calls.at(-1), ["POST", "/login", "application/json", "Bearer anon", "", '{"email":"ana@example.com","password":"wrong"}']);
  });
  await test("send: the answer is checked, then requests carry the new headers", async () => {
    const before = asked.length;
    assert.deepEqual(auth.at(-1), ["Bearer anon", undefined]);
    await page.getByLabel("Password").fill("open");
    await page.getByLabel("Password").press("Enter");
    await shows("Signed in as Ana");
    // Signing in changed a header, so the load asked again, as Ana.
    for (let i = 0; asked.length === before && i < 80; i++) await page.waitForTimeout(25);
    assert.deepEqual(auth.at(-1), ["Bearer t-123", "Ana"]);
    await click("Ping");
    for (let i = 0; calls.at(-1)[1] !== "/ping" && i < 80; i++) await page.waitForTimeout(25);
    assert.deepEqual(calls.at(-1), ["PUT", "/ping", "application/json", "Bearer t-123", "Ana", "[1,2]"]);
    await click("Sign out");
    await shows("Sign in");
    assert.deepEqual(calls.at(-1), ["DELETE", "/session", "", "Bearer t-123", "Ana", null]);
  });
  await test("a custom theme reaches the page", async () => {
    const look = await page.evaluate(() => {
      const css = e => getComputedStyle(document.querySelector(e));
      return [css("body").fontFamily.split(",")[0], css(".b-card").borderRadius, css(".b-btn:not(.b-quiet)").backgroundImage.includes("124, 92, 255")];
    });
    assert.deepEqual(look, ["Georgia", "10px", true]);
  });
  assert.deepEqual(errors, []);
}

{
  const { page, click, main, shows, errors } = await open("../examples/feed.bold");
  const names = () => page.locator(".b-col .b-card:not(.b-out) .b-strong").allInnerTexts();
  await test("example: feed", async () => {
    assert.deepEqual(await names(), ["Tamas Varga", "Grace Chapel", "Andras Kovacs"]);
    await page.getByLabel("What is on your heart?").fill("x".repeat(281));
    await shows("-1 left");
    assert.equal(await page.getByRole("button", { name: "Post", exact: true }).isDisabled(), true);
    await page.getByLabel("What is on your heart?").fill("Written in BOLD");
    await click("Post");
    await shows("Written in BOLD", "0 likes");
    await click("0 likes");
    await shows("1 like");
    await page.getByRole("tab", { name: "Most liked" }).click();
    assert.deepEqual(await names(), ["Grace Chapel", "Andras Kovacs", "Tamas Varga", "You"]);
    await page.getByRole("tab", { name: "Liked by me" }).click();
    assert.deepEqual(await names(), ["You", "Grace Chapel"]);
    await page.getByRole("link", { name: "Profile" }).click();
    await shows("1 post and 1 like received");
    await page.getByLabel("Your name").fill("Brett");
    await page.getByRole("link", { name: "Back to the feed" }).click();
    await click("Delete");
    await shows("31 likes");
    assert.deepEqual(await names(), ["Grace Chapel"]);
    assert.deepEqual(errors, []);
  });
}

{
  const commit = (sha, message, name) => ({ sha, node_id: "x", commit: { message, author: { name, email: "a@b.c", date: "2026-07-16T05:37:45Z" }, tree: {} }, parents: [] });
  const { page, click, shows, errors } = await open("../examples/live-data.bold", async route => {
    const repo = new URL(route.request().url()).pathname.split("/").slice(2, 4).join("/");
    const cors = { "Access-Control-Allow-Origin": "*" };
    if (repo !== "BOLDStudios/bold") return route.fulfill({ status: 404, headers: cors, contentType: "application/json", body: "{}" });
    await route.fulfill({ status: 200, headers: cors, contentType: "application/json", body: JSON.stringify([commit("a1", "Add desktop app manifests\n\nand more", "Brett Raio"), commit("b2", "First", "Brett Raio")]) });
  });
  await test("example: live data", async () => {
    await shows("Add desktop app manifests", "Brett Raio", "2026-07-16", "First");
    await page.getByLabel("owner/repository").fill("nobody/nothing");
    await click("Load");
    await shows("Could not load nobody/nothing", "the server answered 404");
    assert.deepEqual(errors, []);
  });
}

{
  const { page, click, shows, errors, url } = await open("../examples/studio.bold");
  const rows = () => page.evaluate(() => [...document.querySelectorAll("main:not([hidden]) tbody tr:not(.b-out)")].map(tr => tr.cells[0].textContent));
  const dialogOpen = () => page.evaluate(() => document.querySelector("dialog").open);
  const newContact = () => page.locator("main:not([hidden])").getByRole("button", { name: "New contact" }).click();
  await test("sidebar layout and icons", async () => {
    assert.equal(await page.evaluate(() => document.body.className), "b-side");
    assert.equal(await page.locator(".b-nav a svg.b-icon").count(), 3);
    // Only the icons the app uses are shipped, each drawn once.
    const shipped = await page.evaluate(() => [...document.querySelectorAll("symbol")].map(s => s.id.slice(2)));
    assert.deepEqual(shipped, ["arrow-right", "check", "home", "mail", "plus", "settings", "star", "trash", "users", "x"]);
    const side = await page.evaluate(() => { const b = document.querySelector(".b-brand").getBoundingClientRect(), m = document.querySelector("main:not([hidden])").getBoundingClientRect(); return [b.height === innerHeight, b.right <= m.left]; });
    assert.deepEqual(side, [true, true]);
    await page.setViewportSize({ width: 390, height: 780 });
    // On a phone the navigation is a bar along the bottom.
    assert.equal(await page.evaluate(() => { const n = document.querySelector(".b-nav").getBoundingClientRect(); return Math.round(n.bottom) === innerHeight && n.width === innerWidth; }), true);
    await page.setViewportSize({ width: 1280, height: 720 });
    await shows("$34,500", "$54,400", "Maya Okafor");
  });
  await test("a dialog follows its state, however it is closed", async () => {
    assert.equal(await dialogOpen(), false);
    await newContact();
    assert.equal(await dialogOpen(), true);
    assert.equal(await page.getByRole("dialog", { name: "New contact" }).count(), 1);
    await page.keyboard.press("Escape");
    assert.equal(await dialogOpen(), false);
    await newContact();
    await page.getByRole("button", { name: "Close" }).click();
    assert.equal(await dialogOpen(), false);
    await newContact();
    await page.mouse.click(5, 5);   // outside the dialog
    assert.equal(await dialogOpen(), false);
    await newContact();
    await click("Cancel");
    assert.equal(await dialogOpen(), false);
    await newContact();
    assert.equal(await page.getByRole("button", { name: "Add contact" }).isDisabled(), true);
    await page.getByLabel("Name").fill("Zed Ali");
    await page.getByLabel("Email").fill("zed@x.io");
    await page.getByLabel("Value in dollars").fill("900");
    await page.getByLabel("Value in dollars").press("Enter");
    assert.equal(await dialogOpen(), false);
    await shows("$55,300", "5");
  });
  await test("tabs, a table and round icon buttons", async () => {
    await page.getByRole("link", { name: "Contacts" }).click();
    await shows("Jon Reyes");
    assert.deepEqual(await rows(), ["Zed Ali", "Sam Carter", "Priya Shah", "Jon Reyes", "Maya Okafor"]);
    assert.equal(await page.locator("main:not([hidden]) th").count(), 5);
    await page.getByRole("tab", { name: "Leads" }).click();
    assert.deepEqual(await rows(), ["Zed Ali", "Sam Carter", "Jon Reyes"]);
    assert.equal(await page.getByRole("tab", { name: "Leads" }).getAttribute("aria-selected"), "true");
    assert.equal(await page.getByRole("tab", { name: "All" }).getAttribute("aria-selected"), "false");
    // A round button shows only its icon; its words are for screen readers.
    const star = page.locator("tbody tr").first().getByRole("button", { name: "Star" });
    assert.equal(await star.textContent(), "");
    assert.equal(await star.getAttribute("title"), "Star");
    await star.click();
    assert.equal(await page.locator("tbody tr").first().evaluate(tr => tr.classList.contains("b-on")), true);
    assert.equal(await star.locator("svg").evaluate(s => getComputedStyle(s).fill !== "none"), true);
    await page.locator("tbody tr").first().getByRole("button", { name: "Mark as client" }).click();
    assert.deepEqual(await rows(), ["Sam Carter", "Jon Reyes"]);
    await page.getByRole("tab", { name: "Starred" }).click();
    assert.deepEqual(await rows(), ["Zed Ali", "Maya Okafor"]);
    await page.getByRole("tab", { name: "All" }).click();
    // The arrow keys move between tabs.
    await page.keyboard.press("ArrowLeft");
    assert.equal(await page.getByRole("tab", { name: "Starred" }).getAttribute("aria-selected"), "true");
    await page.keyboard.press("ArrowRight");
    assert.equal(await page.getByRole("tab", { name: "All" }).getAttribute("aria-selected"), "true");
    assert.equal(await page.evaluate(() => document.activeElement.textContent), "All");
    await page.getByLabel("Search").fill("CARTER");
    assert.deepEqual(await rows(), ["Sam Carter"]);
    await page.getByLabel("Search").fill("");
  });
  const reorder = to => page.evaluate(to => {
    const s = document.querySelector('select[aria-label="Order"]');
    s.value = to;
    s.onchange();
    const moving = [...document.querySelectorAll("tbody tr")].filter(tr => tr.$g && tr.$g.playState === "running");
    return [moving.length, moving.every(tr => new DOMMatrix(getComputedStyle(tr).transform).m42 !== 0)];
  }, to);
  const gliding = () => page.evaluate(() => [...document.querySelectorAll("tbody tr")].filter(tr => tr.$g && tr.$g.playState === "running").length);
  await test("rows glide to their new places", async () => {
    await page.waitForTimeout(320);
    const before = await page.evaluate(() => Object.fromEntries([...document.querySelectorAll("tbody tr")].map(tr => [tr.cells[0].textContent, tr.getBoundingClientRect().top])));
    // Every row that changes place starts where it was and moves from there.
    const [moving, offset] = await reorder("Name");
    assert.deepEqual(await rows(), ["Jon Reyes", "Maya Okafor", "Priya Shah", "Sam Carter", "Zed Ali"]);
    assert.equal(moving, 4);   // Priya is third either way
    assert.equal(offset, true);
    const started = await page.evaluate(() => Object.fromEntries([...document.querySelectorAll("tbody tr")].map(tr => { if (tr.$g) tr.$g.currentTime = 0; return [tr.cells[0].textContent, Math.round(tr.getBoundingClientRect().top)]; })));
    for (const name of Object.keys(started)) assert.equal(started[name], Math.round(before[name]), name);
    await page.waitForTimeout(320);
    assert.equal(await gliding(), 0);
    assert.deepEqual((await reorder("Value")).slice(0, 1), [2]);   // only Maya and Priya swap
    assert.deepEqual(await rows(), ["Jon Reyes", "Priya Shah", "Maya Okafor", "Sam Carter", "Zed Ali"]);
    // Rows below one that leaves close the gap smoothly once it has gone.
    await page.locator("tbody tr").nth(1).getByRole("button", { name: "Remove" }).click();
    await page.waitForFunction(() => !document.querySelector("tr.b-out"));
    assert.equal(await gliding(), 3);
    assert.deepEqual(await rows(), ["Jon Reyes", "Maya Okafor", "Sam Carter", "Zed Ali"]);
    // An edit that moves nothing measures nothing.
    await page.waitForTimeout(320);
    await page.locator("tbody tr").nth(2).getByRole("button", { name: "Star" }).click();
    assert.equal(await gliding(), 0);
  });
  await test("with reduced motion, rows change places at once", async () => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    assert.deepEqual((await reorder("Newest")).slice(0, 1), [0]);
    assert.deepEqual(await rows(), ["Zed Ali", "Sam Carter", "Jon Reyes", "Maya Okafor"]);
    await page.emulateMedia({ reducedMotion: "no-preference" });
  });
  await test("example: studio keeps its contacts", async () => {
    await page.goto(url + "#/contacts");
    assert.deepEqual(await rows(), ["Zed Ali", "Sam Carter", "Jon Reyes", "Maya Okafor"]);
    await page.getByRole("link", { name: "Settings" }).click();
    await shows("SAVED CONTACTS");
    await click("Remove everyone");
    await shows("0");
    assert.equal(await page.getByRole("button", { name: "Remove everyone" }).isDisabled(), true);
    assert.deepEqual(errors, []);
  });
}

// ---- 1.5: several files, addresses with values, and the newer elements ----
{
  let asked = [];
  const { page, errors, click, shows, url } = await open("world/app.bold", route => {
    asked.push(route.request().url());
    const id = route.request().url().split("/").pop();
    if (id === "9") return route.fulfill({ status: 500, headers: { "access-control-allow-origin": "*" }, body: "{}" });
    return route.fulfill({ headers: { "access-control-allow-origin": "*" }, json: [{ text: `Fact about ${id}` }] });
  });
  const toast = text => page.locator(".b-toast", { hasText: text });
  const at = () => page.evaluate(() => location.hash);
  await test("an app in several files, and nothing fetched for a page nobody opened", async () => {
    await shows("Ana Lopez", "Ben / Okoro", "note []");
    assert.deepEqual(asked, []);
  });
  await test("a whole card is a link, and what is in it still works", async () => {
    await click("Star");
    await toast("Ana Lopez closed").waitFor();
    assert.equal(await at(), "");
    await page.locator(".b-card").first().click({ position: { x: 300, y: 12 } });
    await shows("Person 7, seen 0", "Fact about 7");
    assert.equal(await at(), "#/people/7/profile");
    assert.equal(await page.title(), "Person \u00b7 World");
    await click("Seen");
    await shows("seen 1");
  });
  await test("values change with the address, and so does what is fetched", async () => {
    await page.getByRole("link", { name: "Next person" }).click();
    await shows("Person 8, seen 1", "Fact about 8");
    await page.getByRole("link", { name: "Next person" }).click();
    await shows("No facts:");
    assert.deepEqual(asked.map(a => a.split("/").pop()), ["7", "8", "9"]);
    await click("Back");
    await shows("Person 8");
    await click("Back");
    await shows("Person 7");
    await click("Back");
    await shows("People");
  });
  await test("text in an address is written safely and read back", async () => {
    await page.getByRole("link", { name: "About Ben / Okoro" }).click();
    await shows("Ben / Okoro 1");
    assert.equal(await at(), "#/topic/Ben%20%2F%20Okoro/1");
    await page.getByRole("link", { name: "Next part" }).click();
    await shows("Ben / Okoro 2");
    await page.goto(url + "#/topic/%C3%84rger/12");
    await shows("\u00c4rger 12");
    await page.goto(url + "#/topic/x/abc"); // not a number: the first page, not a broken one
    await shows("People");
    await click("Open the first");
    await shows("Person 7");
    await page.goBack();
    await shows("People");
  });
  await test("a page opens where you left it, and a new one at its top", async () => {
    await page.setViewportSize({ width: 900, height: 300 });
    await page.evaluate(() => scrollTo(0, 220));
    const was = await page.evaluate(() => scrollY);
    assert.ok(was > 60);
    await page.getByRole("link", { name: "About Ben / Okoro" }).focus();
    await page.keyboard.press("Enter");
    await shows("Ben / Okoro 1");
    assert.equal(await page.evaluate(() => scrollY), 0);
    await page.goBack();
    await shows("People");
    await page.waitForFunction(() => scrollY > 60);
    await page.setViewportSize({ width: 1280, height: 800 });
  });
  await test("menu: mouse, arrow keys, Escape, and Undo in a toast", async () => {
    const menu = page.getByRole("button", { name: "Tools" }), pop = page.locator(".b-pop");
    await menu.click();
    assert.equal(await menu.getAttribute("aria-expanded"), "true");
    const on = text => page.waitForFunction(t => document.activeElement.textContent.trim() === t, text);
    await on("Remove everyone");
    await page.keyboard.press("ArrowDown");
    await on("Numbers");
    await page.keyboard.press("ArrowUp");
    await page.keyboard.press("ArrowUp");
    await on("Close");
    await page.keyboard.press("Escape");
    assert.equal(await pop.isVisible(), false);
    await menu.click();
    const box = await pop.boundingBox();
    assert.ok(box.x >= 0 && box.x + box.width <= 1280, JSON.stringify(box));
    await page.getByRole("button", { name: "Remove everyone" }).click();
    assert.equal(await pop.isVisible(), false);
    await page.waitForFunction(() => !document.querySelector("main:not([hidden]) .b-card"));
    await toast("Everyone removed").getByRole("button", { name: "Undo" }).click();
    await shows("Ana Lopez", "Ben / Okoro");
    await menu.click();
    await page.mouse.click(5, 500);
    assert.equal(await pop.isVisible(), false);
  });
  await test("keys on the keyboard, but not while typing", async () => {
    await page.keyboard.press("n");
    await page.keyboard.press("n");
    await shows("note [nn]");
    await page.keyboard.press("Control+k");
    await page.getByLabel("Find").fill("");
    await page.getByLabel("Find").pressSequentially("nano");
    assert.equal(await page.getByLabel("Find").inputValue(), "nano");
    await page.keyboard.press("Escape");
    await page.waitForFunction(() => !document.querySelector("dialog[open]"));
    await page.keyboard.press("Escape");
    await shows("note []");
  });
  await test("charts draw their values, and say them to a screen reader", async () => {
    await page.goto(url + "#/numbers");
    await shows("Plays by day");
    const bars = () => page.locator(".b-c-bar > div").evaluateAll(all => all.map(d => { const r = d.getBoundingClientRect(); return [Math.round(r.top), Math.round(r.height)]; }));
    await page.waitForTimeout(700);
    const [mon, tue, wed] = await bars();
    assert.ok(Math.abs(tue[1] / mon[1] - 2.5) < .15, `${mon} ${tue}`);
    assert.ok(Math.abs(mon[1] / wed[1] - 2) < .2, `${mon} ${wed}`);
    assert.ok(wed[0] >= mon[0] + mon[1] - 2, "a loss hangs under the line");
    const lists = await page.locator(".b-c-list").allTextContents();
    assert.match(lists[0], /Mon.*12.*Tue.*thirty.*Wed.*-6/s);
    assert.match(lists[1], /Week 1.*1\.5.*Week 5.*7\.5/s);
    await page.locator(".b-c-box").first().hover();
    await page.locator(".b-c-tip", { hasText: "thirty" }).waitFor();
    await click("Scale");
    await page.waitForTimeout(700);
    const [bigger] = await bars();
    assert.ok(bigger[1] > mon[1]);
  });
  await test("progress is a meter that moves", async () => {
    const meter = page.getByRole("progressbar");
    const value = () => meter.evaluate(m => [m.getAttribute("aria-valuenow"), m.getAttribute("aria-valuemax") ?? "100"].map(Number)).then(([a, b]) => a / b);
    assert.equal(await value(), .75);
    await shows("3 of 4");
    await click("More");
    assert.equal(await value(), 1);
    await click("More");
    assert.equal(await value(), 1);
  });
  await test("timers run while the page is looked at", async () => {
    await page.waitForFunction(() => /Ticks [1-9]/.test(document.querySelector("main:not([hidden])").innerText));
    await shows("ago 2 h ago", "time true");
  });
  await test("a photo is made small enough to keep", async () => {
    const big = await page.evaluate(() => {
      const c = document.createElement("canvas"), g = c.getContext("2d");
      c.width = 3000; c.height = 2000;
      const d = g.createImageData(3000, 2000);
      for (let i = 0; i < d.data.length; i++) d.data[i] = i % 4 === 3 ? 255 : (i * 2654435761 >>> 24) & 255;
      g.putImageData(d, 0, 0);
      return c.toDataURL("image/png").split(",")[1];
    });
    await page.locator("input[type=file]").setInputFiles({ name: "a.png", mimeType: "image/png", buffer: Buffer.from(big, "base64") });
    const picture = page.getByRole("img", { name: "Chosen" });
    await picture.waitFor();
    const [src, w, h] = await picture.evaluate(async i => { await i.decode(); return [i.src, i.naturalWidth, i.naturalHeight]; });
    assert.ok(src.startsWith("data:image/jpeg") && src.length <= 300000, src.length);
    assert.ok(Math.abs(w / h - 1.5) < .02 && w <= 1280, `${w}x${h}`);
    await page.locator("input[type=file]").setInputFiles({ name: "a.txt", mimeType: "text/plain", buffer: Buffer.from("not a picture") });
    await toast("could not be read as a picture").waitFor();
  });
  await test("light and dark follow the device, then the person", async () => {
    const back = () => page.evaluate(() => getComputedStyle(document.body).backgroundColor);
    const is = async want => { for (let i = 0; i < 40 && await back() !== want; i++) await page.waitForTimeout(25); assert.equal(await back(), want); };
    const dark = "rgb(7, 11, 20)", light = "rgb(250, 249, 247)";
    await page.emulateMedia({ colorScheme: "dark" });
    await is(dark);
    await page.emulateMedia({ colorScheme: "light" });
    await is(light);
    await page.getByRole("tab", { name: "Dark" }).click();
    await is(dark);
    await page.reload();
    await is(dark);
    await page.getByRole("tab", { name: "Auto" }).click();
    await is(light);
    await page.emulateMedia({ colorScheme: null });
  });
  await test("the same thing moves from page to page, unless motion is off", async () => {
    await page.goto(url);
    await shows("People");
    const names = () => page.evaluate(() => [...document.querySelectorAll("[data-as]")].map(e => e.style.viewTransitionName).filter(Boolean));
    await page.evaluate(() => { const real = document.startViewTransition.bind(document); window.moves = 0; document.startViewTransition = f => { window.moves++; return real(f); }; });
    await page.getByRole("link", { name: "Open" }).first().click();
    await shows("Person 7");
    assert.equal(await page.evaluate(() => window.moves), 1);
    await page.waitForTimeout(600);
    assert.deepEqual(await names(), []);
    await page.emulateMedia({ reducedMotion: "reduce" });
    await click("Back");
    await shows("People");
    assert.equal(await page.evaluate(() => window.moves), 1);
    assert.deepEqual(errors, []);
  });
}

await browser.close();
host.close();
console.log(`${passed} browser tests passed`);
