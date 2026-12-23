// What a web page needs to run BOLD for real, shared by the Playground and
// BOLD Code: previews that work like bld dev, and colored source text.
//
// A preview runs in a locked frame that cannot touch the page around it. Its
// saved state, its /data/ server and its BOLD Base stand-in live out here, in
// a "world", so they outlast a rebuild and two previews can share them.

/* Runs inside the frame, before the app. */
function boldInside(box, scroll) {
  var tell = function (m) { m.bold = 1; parent.postMessage(m, "*"); };
  var has = function (k) { return Object.prototype.hasOwnProperty.call(box, k); };
  var kept = {
    getItem: function (k) { return has(k) ? box[k] : null; },
    setItem: function (k, v) { box[k] = String(v); tell({ keep: box }); },
    removeItem: function (k) { delete box[k]; tell({ keep: box }); },
    clear: function () { box = {}; tell({ keep: box }); },
    key: function (i) { return Object.keys(box)[i] || null; },
    get length() { return Object.keys(box).length; },
  };
  try { Object.defineProperty(window, "localStorage", { configurable: true, value: kept }); } catch (e) {}
  var waiting = {}, n = 0, real = window.fetch;
  window.fetch = function (address, options) {
    if (typeof address !== "string" || !/^\/(data\/|__base$)/.test(address)) return real(address, options);
    var o = options || {}, h = o.headers || {}, id = ++n;
    return new Promise(function (ok) {
      waiting[id] = ok;
      tell({ ask: id, address: address, method: (o.method || "GET").toUpperCase(), body: o.body || "", token: String(h.Authorization || "").replace(/^Bearer /, "") });
    });
  };
  addEventListener("message", function (e) {
    var m = e.data;
    if (e.source !== parent || !m || !m.bold) return;
    if (m.changed) return void window.dispatchEvent(new Event("visibilitychange"));
    var ok = waiting[m.answer];
    delete waiting[m.answer];
    if (ok) ok(new Response(m.body, { status: m.status, headers: { "Content-Type": "application/json" } }));
  });
  var at = function () { tell({ at: location.hash, scroll: scrollY }); }, timer;
  addEventListener("hashchange", function () { setTimeout(at, 50); });
  addEventListener("scroll", function () { clearTimeout(timer); timer = setTimeout(at, 120); }, { passive: true });
  if (scroll) addEventListener("load", function () { scrollTo(0, scroll); });
  addEventListener("error", function (e) { tell({ error: String(e.message || "").replace(/^Uncaught (Error: )?/, "") }); });
  addEventListener("unhandledrejection", function (e) { tell({ error: String(e.reason && e.reason.message || e.reason) }); });
}

/* The same addresses and answers as bld dev's data server: bld/src/data.rs. */
function boldData(store, method, address, body) {
  var parts = address.slice(6).split("?")[0].replace(/\/$/, "").split("/");
  var name = parts[0], reply = function (status, value) { return { status: status, value: value }; };
  if (!/^[A-Za-z0-9_-]+$/.test(name)) return reply(400, { message: "a collection name is made of letters, digits, - and _" });
  var items = Object.prototype.hasOwnProperty.call(store, name) ? store[name] : (store[name] = []);
  var id = parts.length > 1 ? Number(parts[1]) : null, one = id !== null;
  var at = items.findIndex(function (x) { return x.id === id; }), sent = null;
  try { sent = body ? JSON.parse(body) : null; } catch (e) {}
  if (method === "GET" && !one) return reply(200, items);
  if (one && at < 0) return reply(404, { message: "there is nothing in " + name + " with id " + parts[1] });
  if (method === "GET") return reply(200, items[at]);
  var changes = (method === "PATCH" || method === "PUT") && one;
  if (method === "POST" && !one || changes) {
    if (sent === null || typeof sent !== "object" || Array.isArray(sent)) return reply(400, { message: "send one JSON object, such as {\"text\":\"Hello\"}" });
    if (changes) items[at] = Object.assign({}, method === "PUT" ? {} : items[at], sent, { id: id });
    else {
      at = items.length;
      items.push(Object.assign({}, sent, { id: items.reduce(function (most, x) { return Math.max(most, x.id); }, 0) + 1 }));
    }
    return { status: changes ? 200 : 201, value: items[at], changed: true };
  }
  if (method === "DELETE" && one) {
    items.splice(at, 1);
    return { status: 200, value: {}, changed: true };
  }
  return reply(405, { message: method + " is not something " + address + " can do" });
}

/* Previews. `call` is compile.call from bld-web.js. */
function BoldLive(call) {
  var views = [];
  addEventListener("message", function (e) {
    var m = e.data, v = views.find(function (v) { return v.frame.contentWindow === e.source; });
    if (!v || !m || !m.bold || !v.world) return;
    if (m.keep) { v.box = v.world.boxes[v.who] = m.keep; v.world.save(); }
    else if (m.error) { if (v.onerror) v.onerror(m.error); }
    else if (m.ask) v.answer(m);
    else if ("at" in m) { v.at = m.at; v.scroll = m.scroll; }
  });

  function View(frame, who) {
    this.frame = frame;
    this.who = who;
    this.at = "";
    this.scroll = 0;
    this.url = null;
  }
  View.prototype.answer = function (m) {
    var w = this.world, source = this.source, reply;
    if (m.address === "/__base") {
      var seed = crypto.getRandomValues(new Uint32Array(2));
      reply = call({ op: "base", main: source.main, files: source.files, store: w.base, body: m.body, token: m.token, now: Date.now(), seed: (seed[0] & 0xfffff) * 4294967296 + seed[1] });
      var was = JSON.stringify(w.base);
      w.base = reply.store;
      reply.changed = JSON.stringify(w.base) !== was && !/"op":"auth\./.test(m.body);
      reply.value = reply.body;
      w.save();
    } else {
      reply = boldData(w.data, m.method, m.address, m.body);
      if (reply.changed) w.save();
    }
    this.frame.contentWindow.postMessage({ bold: 1, answer: m.ask, status: reply.status, body: JSON.stringify(reply.value) }, "*");
    if (!reply.changed) return;
    // Anyone else looking at the same world sees it at once.
    for (var v of views) if (v !== this && v.world === w && v.frame.contentWindow) v.frame.contentWindow.postMessage({ bold: 1, changed: 1 }, "*");
  };
  // Shows a page the compiler made. A blob address, unlike srcdoc, lets the
  // links between an app's own pages work.
  View.prototype.show = function (html, source, world) {
    if (this.world !== world) { this.at = ""; this.scroll = 0; }
    this.world = world;
    this.source = source;
    var safe = function (v) { return JSON.stringify(v).replace(/</g, "\\u003c"); };
    var inside = "<script>(" + boldInside + ")(" + safe(world.boxes[this.who] || {}) + "," + (this.scroll || 0) + ")</" + "script>";
    var next = URL.createObjectURL(new Blob([html.replace(/<body[^>]*>/, function (b) { return b + inside; })], { type: "text/html" }));
    this.frame.contentWindow.location.replace(next + this.at);
    if (this.url) URL.revokeObjectURL(this.url);
    this.url = next;
  };
  // A program has no page of its own, so its output gets a simple one.
  View.prototype.print = function (text) {
    this.show('<!DOCTYPE html><meta charset="utf-8"><body style="margin:0;padding:24px;background:#0a0a0f;color:#eceaf2;font:13.5px/1.8 ui-monospace,Menlo,Consolas,monospace;white-space:pre-wrap">' + text.replace(/&/g, "&amp;").replace(/</g, "&lt;"), null, BoldLive.world());
  };
  return {
    view: function (frame, who) { var v = new View(frame, who || "one"); views.push(v); return v; },
  };
}
/* Where an app keeps things: saved state for each person, and shared data. */
BoldLive.world = function (from, save) {
  from = from || {};
  return { boxes: from.boxes || {}, data: from.data || {}, base: from.base || {}, save: save || function () {} };
};

/* Source text as colored HTML, one string for each line. */
function boldColors(words) {
  var elements = new Set(words.elements.concat(words.top)), clauses = new Set(words.clauses);
  var core = new Set("let mut fn struct action state saved derive component load shared collection import return if else for in while match true false Bool Int Float String then else and at by of as from read write everyone members owner photos mine take oldest every key one only narrow to".split(" "));
  var esc = function (s) { return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;"); };
  var span = function (c, s) { return '<span class="' + c + '">' + esc(s) + "</span>"; };
  function code(s, first) {
    return s.replace(/[A-Za-z_]\w*|\d[\d_.]*|[^A-Za-z_\d]+/g, function (w, at) {
      if (/^\d/.test(w)) return span("n", w);
      if (!/^\w/.test(w)) return esc(w);
      var lead = first && !s.slice(0, at).trim(), after = s[at + w.length];
      if (w === "true" || w === "false") return span("n", w);
      if (s[at - 1] !== "." && after !== ":" && (lead && elements.has(w) || core.has(w) && after !== "(")) return span("k", w);
      if (s[at - 1] !== "." && clauses.has(w) && after !== "(" && after !== ":") return span("at", w);
      if (/^[A-Z]/.test(w) || after === "(") return span("fn", w);
      return esc(w);
    });
  }
  // Walks a line once: text in quotes may hold {code}, which may hold text.
  function line(s) {
    var out = "", i = 0, from = 0, first = true;
    var flush = function () { if (i > from) { out += code(s.slice(from, i), first); if (s.slice(from, i).trim()) first = false; } };
    while (i < s.length) {
      if (s[i] === "/" && s[i + 1] === "/") { flush(); return out + span("c", s.slice(i)); }
      if (s[i] !== '"') { i++; continue; }
      flush();
      first = false;
      var start = i++;
      while (i < s.length && s[i] !== '"') {
        if (s[i] === "\\") { i += 2; continue; }
        if (s[i] !== "{") { i++; continue; }
        var deep = 0, open = i, quoted = false;
        for (; i < s.length; i++) {
          if (s[i] === '"' && s[i - 1] !== "\\") quoted = !quoted;
          if (!quoted && s[i] === "{") deep++;
          if (!quoted && s[i] === "}" && !--deep) break;
        }
        if (i >= s.length) { i = open + 1; break; }
        out += span("s", s.slice(start, open)) + span("at", "{") + line(s.slice(open + 1, i)) + span("at", "}");
        start = ++i;
      }
      i = Math.min(i + 1, s.length);
      out += span("s", s.slice(start, i));
      from = i;
    }
    flush();
    return out;
  }
  return function (text) { return text.split("\n").map(line); };
}
