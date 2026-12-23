// Asks BOLD Base and its two stand-ins the same questions and compares what
// they answer: `bld dev`, and the one inside the Playground and BOLD Code.
//
//   node bold-web/test/base.mjs
//
// To include a real database, set up the collections, then name it:
//   BOLD_BASE_SECRET=bb_sk_... bld base push bold-web/test/shared.bold
//   BOLD_BASE_URL=https://.../base BOLD_BASE_KEY=bb_pk_... node bold-web/test/base.mjs
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { copyFileSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const bld = process.env.BLD || join(here, "../../bld/target/release/bld");
const { compile } = createRequire(import.meta.url)("../bld-web.js");

const over = (address, key) => async (op, args, token) => {
  const r = await fetch(address, { method: "POST", headers: { "Content-Type": "application/json", "x-bold-key": key, ...(token ? { Authorization: "Bearer " + token } : {}) }, body: JSON.stringify({ op, args }) });
  return { status: r.status, body: await r.json() };
};
const dir = mkdtempSync(join(tmpdir(), "bold-base-"));
copyFileSync(join(here, "shared.bold"), join(dir, "shared.bold"));
const dev = spawn(bld, ["dev", join(dir, "shared.bold"), "4611"], { stdio: ["ignore", "pipe", "inherit"] });
await new Promise(ok => dev.stdout.once("data", ok));

let store = {}, seed = 1;
const files = { "shared.bold": readFileSync(join(here, "shared.bold"), "utf8") };
const inside = async (op, args, token) => {
  const r = compile.call({ op: "base", main: "shared.bold", files, store, body: JSON.stringify({ op, args }), token: token || "", now: Date.now(), seed: seed++ * 1000003 });
  store = r.store;
  return { status: r.status, body: r.body };
};
const all = { "bld dev": over("http://127.0.0.1:4611/__base", "dev"), "in the browser": inside };
if (process.env.BOLD_BASE_URL) all["BOLD Base"] = over(process.env.BOLD_BASE_URL, process.env.BOLD_BASE_KEY);

const run = Date.now().toString(36);
// One person's visit, as a list of [what was asked, status, what matters in the answer].
async function visit(ask) {
  const log = [], ids = new Map();
  // Ids and times differ everywhere, so they are named in the order seen.
  const plain = v => v === null || typeof v !== "object" ? (typeof v === "string" && /^[0-9a-f]{8}-[0-9a-f-]{27}$/.test(v) ? ids.get(v) ?? (ids.set(v, "id" + (ids.size + 1)), ids.get(v)) : typeof v === "string" && /^\d{4}-\d\d-\d\dT/.test(v) ? "time" : v)
    : Array.isArray(v) ? v.map(plain) : Object.fromEntries(Object.keys(v).sort().map(k => [k, plain(v[k])]));
  const pick = b => {
    if (b.error) return { error: b.error.code };
    if (b.session) return { user: plain({ email: b.user.email, name: b.user.display_name, id: b.user.id, confirmed: b.user.email_confirmed }), session: Object.keys(b.session).filter(k => /^(access_token|refresh_token|expires_at)$/.test(k)).sort() };
    if (b.user) return { user: plain({ email: b.user.email, name: b.user.display_name, id: b.user.id }) };
    const one = r => ({ data: plain(r.data), owner: plain(r.owner_id), id: plain(r.id), created: plain(r.created_at), changed: plain(r.updated_at) });
    if (b.record) return { record: one(b.record) };
    if (b.records) return { records: b.records.map(one), total: b.total };
    return plain(b);
  };
  const does = async (what, op, args, token) => {
    const r = await ask(op, args, token);
    log.push([what, r.status, pick(r.body)]);
    return r.body;
  };
  const mail = n => `${n}-${run}@example.com`;
  await does("sign up with a bad address", "auth.signup", { email: "nobody", password: "long enough" });
  await does("sign up with a short password", "auth.signup", { email: mail("ann"), password: "short" });
  const ann = await does("sign up", "auth.signup", { email: mail("Ann"), password: "long enough", display_name: " Ann " });
  await does("sign up twice", "auth.signup", { email: mail("ann"), password: "long enough" });
  const ben = await does("sign up without a name", "auth.signup", { email: mail("ben"), password: "long enough" });
  const a = ann.session.access_token, b = ben.session.access_token;
  await does("sign in, wrong password", "auth.signin", { email: mail("ann"), password: "not this one" });
  await does("sign in, nobody", "auth.signin", { email: mail("who"), password: "long enough" });
  const again = await does("sign in", "auth.signin", { email: mail("ANN"), password: "long enough" });
  await does("who am I", "auth.user", {}, a);
  await does("who am I, signed out", "auth.user", {});
  await does("who am I, made up", "auth.user", {}, "bbs_" + "0".repeat(64));
  await does("rename", "auth.update", { display_name: "Ann B" }, a);
  await does("reset for a stranger", "auth.reset_request", { email: mail("who") });

  const x = (title, kind, count) => ({ title, kind, count });
  await does("anyone adds", "data.insert", { collection: "conf_open", data: x("first", run, 1) });
  const own = (await does("a member adds", "data.insert", { collection: "conf_open", data: x("second", run, 2) }, a)).record;
  await does("a member adds more", "data.insert", { collection: "conf_open", data: x("third", run + "!", 3) }, b);
  await does("a field that is not there", "data.insert", { collection: "conf_open", data: { ...x("a", run, 1), extra: 1 } }, a);
  await does("no such collection", "data.insert", { collection: "conf_none", data: {} }, a);
  await does("members only, signed out", "data.insert", { collection: "conf_room", data: x("a", run, 1) });
  await does("list", "data.list", { collection: "conf_open", where: { kind: run }, order: "created_at.asc", limit: 10, offset: 0 });
  await does("list, newest first", "data.list", { collection: "conf_open", where: { kind: run }, order: "created_at.desc", limit: 1, offset: 0 });
  await does("list, second page", "data.list", { collection: "conf_open", where: { kind: run }, order: "created_at.desc", limit: 1, offset: 1 });
  await does("list by two fields", "data.list", { collection: "conf_open", where: { kind: run, count: 2 }, order: "created_at.desc", limit: 5, offset: 0 });
  await does("list nothing", "data.list", { collection: "conf_open", where: { kind: run + "?" }, order: "created_at.desc", limit: 5, offset: 0 });
  await does("a room, signed out", "data.list", { collection: "conf_room", where: {}, limit: 5, offset: 0 });
  await does("get", "data.get", { collection: "conf_open", id: own.id });
  await does("change", "data.update", { collection: "conf_open", id: own.id, data: { title: "changed" } }, a);
  await does("change, somebody else", "data.update", { collection: "conf_open", id: own.id, data: { title: "mine now" } }, b);
  await does("change, signed out", "data.update", { collection: "conf_open", id: own.id, data: { title: "mine now" } });
  await does("delete, somebody else", "data.delete", { collection: "conf_open", id: own.id }, b);
  const secret = (await does("keep something", "data.insert", { collection: "conf_mine", data: x("secret", run, 0) }, a)).record;
  await does("see your own", "data.list", { collection: "conf_mine", where: { kind: run }, limit: 5, offset: 0 }, a);
  await does("not somebody else's", "data.list", { collection: "conf_mine", where: { kind: run }, limit: 5, offset: 0 }, b);
  await does("not by its id either", "data.get", { collection: "conf_mine", id: secret.id }, b);
  await does("delete", "data.delete", { collection: "conf_open", id: own.id }, a);
  await does("delete twice", "data.delete", { collection: "conf_open", id: own.id }, a);
  await does("get what is gone", "data.get", { collection: "conf_open", id: own.id });

  await does("new password, wrong old one", "auth.password", { current_password: "nope nope", new_password: "another one" }, a);
  await does("new password, too short", "auth.password", { current_password: "long enough", new_password: "x" }, a);
  await does("new password", "auth.password", { current_password: "long enough", new_password: "another one" }, a);
  await does("the old one is gone", "auth.signin", { email: mail("ann"), password: "long enough" });
  await does("the new one works", "auth.signin", { email: mail("ann"), password: "another one" });
  await does("this session goes on", "auth.user", {}, a);
  await does("the other session", "auth.user", {}, again.session.access_token);
  const fresh = await does("refresh", "auth.refresh", { refresh_token: ben.session.refresh_token });
  await does("the refreshed session", "auth.user", {}, fresh.session.access_token);
  await does("the session before it", "auth.user", {}, b);
  await does("refresh with a used token", "auth.refresh", { refresh_token: ben.session.refresh_token });
  await does("which ends every session", "auth.user", {}, fresh.session.access_token);
  await does("sign out", "auth.signout", {}, a);
  await does("signed out", "auth.user", {}, a);
  return log;
}

const seen = {};
for (const [name, ask] of Object.entries(all)) seen[name] = await visit(ask);
dev.kill();
rmSync(dir, { recursive: true });
const names = Object.keys(seen), first = names.at(-1);
let differ = 0;
for (const [i, want] of seen[first].entries()) for (const name of names) {
  try { assert.deepEqual(seen[name][i], want); } catch { differ++; console.log(`${want[0]}\n   ${first}: ${JSON.stringify(want.slice(1))}\n   ${name}: ${JSON.stringify(seen[name][i].slice(1))}`); }
}
if (differ) { console.log(`${differ} answers differ`); process.exit(1); }
console.log(`ok   ${seen[first].length} questions, the same answers from ${names.join(", ")}`);
