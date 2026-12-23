// BOLD Code: an editor, a terminal and a live preview around the real BOLD
// compiler. make-terminal.js puts this, live.js, the compiler and the starter
// projects into one page, site/terminal.html.
//
// Everything you write stays in this browser until you export or build it.
function boldCode(START, call) {
  "use strict";
  var $ = function (id) { return document.getElementById(id); };
  var esc = function (s) { return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;"); };
  var mac = /Mac|iPhone|iPad/.test(navigator.platform), MOD = mac ? "\u2318" : "Ctrl+";
  var VERSION = call({ op: "version" }), colors = boldColors(call({ op: "words" }));

  /* ---------------- What is kept in this browser ---------------- */
  var full = false;
  var keep = {
    get: function (k) { try { return JSON.parse(localStorage.getItem("bold-code:" + k)); } catch (e) { return null; } },
    set: function (k, v) {
      try { localStorage.setItem("bold-code:" + k, JSON.stringify(v)); return true; }
      catch (e) { if (!full) { full = true; setTimeout(function () { say("This browser has no more room to save in. Use <b>export</b> to keep your work, and <b>data clear</b> to make room.", "bad"); }); } return false; }
    },
    drop: function (k) { try { localStorage.removeItem("bold-code:" + k); } catch (e) {} },
  };

  /* ---------------- Projects ---------------- */
  var saved = keep.get("projects") || {}, projects = START.map(function (p) {
    var s = saved[p.id];
    return Object.assign({}, p, { files: Object.assign({}, s ? s.files : p.files), changed: !!s, file: s && s.file, open: s && s.open });
  });
  Object.keys(saved).forEach(function (id) {
    var s = saved[id];
    if (s.mine) projects.push({ id: id, name: s.name, sub: "Yours", group: "yours", color: "linear-gradient(135deg,#d6d3e4,#8f8ba6)", mono: initials(s.name), files: s.files, file: s.file, open: s.open, mine: true, changed: true });
  });
  projects.forEach(settle);
  var cur = find(keep.get("at")) || projects[0], last = null, bin = [];

  function initials(name) { return name.split(/\s+/).slice(0, 2).map(function (w) { return w[0] || ""; }).join("").toUpperCase(); }
  function find(id) { return projects.find(function (p) { return p.id === id; }); }
  function names(p) { return Object.keys(p.files).sort(function (a, b) { return (b === "app.bold") - (a === "app.bold") || a.split("/").length - b.split("/").length || (a < b ? -1 : 1); }); }
  function settle(p) {
    if (!(p.file in p.files)) p.file = names(p)[0];
    p.open = (p.open || names(p).slice(0, 3)).filter(function (f) { return f in p.files; });
    if (p.file && p.open.indexOf(p.file) < 0) p.open.push(p.file);
  }
  // An app has app.bold. Without one, every file is a program of its own.
  function mainOf(p) { return "app.bold" in p.files ? "app.bold" : p.file; }
  function save() {
    var all = {};
    projects.forEach(function (p) { if (p.changed) all[p.id] = { files: p.files, file: p.file, open: p.open, mine: p.mine, name: p.mine ? p.name : undefined }; });
    keep.set("projects", all);
  }
  // Remembers how things were, for undo.
  function mark(what) { bin.push({ what: what, id: cur.id, files: Object.assign({}, cur.files), file: cur.file, open: cur.open.slice(), changed: cur.changed }); if (bin.length > 30) bin.shift(); }

  /* ---------------- What apps store ---------------- */
  var worlds = {};
  function world(p) {
    if (worlds[p.id]) return worlds[p.id];
    var from = keep.get("world:" + p.id), timer;
    if (!from && p.sample) from = { base: call({ op: "sample", store: p.sample, now: Date.now() }) };
    var w = BoldLive.world(from, function () {
      clearTimeout(timer);
      timer = setTimeout(function () { keep.set("world:" + p.id, { boxes: w.boxes, data: w.data, base: w.base }); }, 200);
    });
    return worlds[p.id] = w;
  }

  /* ---------------- Building ---------------- */
  var live = BoldLive(call), one = live.view($("out"), "one"), two = live.view($("out2"), "two");
  [one, two].forEach(function (v) {
    v.onerror = function (text) { say('<span class="bad">the app stopped</span> ' + esc(text)); };
  });
  function compile(p, main, release) {
    var t = performance.now(), r = call({ op: "build", main: main, files: p.files, release: !!release });
    r.ms = performance.now() - t;
    r.main = main;
    r.errors = r.errors || [];
    return r;
  }
  function show(r) {
    var app = r.kind === "app";
    $("two").disabled = !app;
    if (!app) return one.print(r.output + r.errors.map(function (e) { return "\n" + e.kind + ", line " + e.line + ": " + e.message; }).join("").replace(r.output ? "" : "\n", ""));
    var source = { main: r.main, files: Object.assign({}, cur.files) };
    [one, two].forEach(function (v) { if (!v.frame.hidden) v.show(r.html, source, world(cur)); });
  }
  function build() {
    last = compile(cur, mainOf(cur), cur.live);
    cur.bad = last.errors.length;
    if (last.ok || last.kind === "program") show(last);
    var n = last.errors.length;
    $("sbState").innerHTML = n ? '<span class="bad">&#10007; ' + n + (n === 1 ? " problem" : " problems") + "</span>" : '<span class="ok">&#10003;</span> built in ' + ms(last.ms);
    $("sbSize").textContent = last.html ? size(last.html.length) : "";
    $("tbDot").style.cssText = n ? "background:var(--rose);box-shadow:0 0 8px var(--rose)" : "";
    $("viewName").textContent = last.kind === "program" ? "OUTPUT" : cur.live ? "LIVE PREVIEW, REAL BOLD BASE" : "LIVE PREVIEW";
    paint();
    dots();
    return last;
  }
  function ms(t) { return t < 10 ? t.toFixed(1) + " ms" : Math.round(t) + " ms"; }
  function size(n) { return n < 1024 ? n + " bytes" : (n / 1024).toFixed(1) + " KB"; }

  /* ---------------- Sidebar, tabs and files ---------------- */
  function dots() {
    projects.forEach(function (p) {
      var d = document.querySelector('[data-project="' + p.id + '"] .status');
      if (d) { d.className = "status" + (p.bad ? " bad" : ""); d.title = p.bad ? "Has problems" : "Compiles"; }
    });
    var bad = new Set((last && last.errors || []).map(function (e) { return e.file; }));
    document.querySelectorAll("[data-file]").forEach(function (el) {
      var dot = el.querySelector(".fdot");
      (dot || el).classList.toggle("bad", bad.has(el.dataset.file));
    });
    $("switch").querySelector('[data-to="code"]').classList.toggle("bad", bad.size > 0);
  }
  function sidebar() {
    var wanted = $("searchBox").value.trim().toLowerCase(), html = "";
    [["core", "CORE"], ["client", "CLIENTS"], ["learn", "LEARN"], ["yours", "YOURS"]].forEach(function (g) {
      var all = projects.filter(function (p) { return p.group === g[0] && (p.name + " " + p.sub).toLowerCase().indexOf(wanted) >= 0; });
      if (!all.length) return;
      html += (html ? '<div class="divider"></div>' : "") + '<div class="section-label">' + g[1] + "</div>" + all.map(function (p) {
        return '<button class="proj' + (p === cur ? " active" : "") + '" data-project="' + p.id + '"' + (p === cur ? ' aria-current="true"' : "") + '><span class="mono-icon" style="background:' + p.color + '">' + esc(p.mono) + '</span><span class="meta"><span class="name" style="display:block">' + esc(p.name) + '</span><span class="sub" style="display:block">' + esc(p.sub) + '</span></span><span class="status"></span></button>';
      }).join("");
    });
    $("projects").innerHTML = (html || '<div class="section-label">NOTHING BY THAT NAME</div>') + '<button class="add-proj">New project</button>';
    dots();
  }
  function files() {
    $("tabs").innerHTML = cur.open.map(function (f) {
      return '<button class="tab' + (f === cur.file ? " active" : "") + '" data-file="' + esc(f) + '"><span class="fdot"></span>' + esc(f) + (cur.open.length > 1 ? '<span class="x" data-close="' + esc(f) + '" title="Close">&#215;</span>' : "") + "</button>";
    }).join("");
    var folder = "";
    $("filetree").innerHTML = '<div class="ft-head"><span class="ft-label">FILES</span><span style="display:flex"><button class="mini" data-do="rename" title="Rename this file" aria-label="Rename this file">&#9998;</button><button class="mini" data-do="new" title="New file" aria-label="New file">+</button></span></div>' + names(cur).map(function (f) {
      var at = f.lastIndexOf("/") + 1, dir = f.slice(0, at), head = dir !== folder ? '<div class="ft-folder">' + esc(dir) + "</div>" : "";
      folder = dir;
      return head + '<button class="ft-item' + (f === cur.file ? " on" : "") + '" data-file="' + esc(f) + '"><i></i>' + esc(f.slice(at)) + "</button>";
    }).join("");
    $("tbProject").innerHTML = "<b>" + esc(cur.name) + "</b> &nbsp;" + esc(cur.file || "");
    $("termProj").textContent = cur.id;
    $("termPrompt").innerHTML = esc(cur.id) + " &#10095;";
    dots();
  }
  function openFile(f, line) {
    if (!(f in cur.files)) return;
    var other = f !== cur.file;
    cur.file = f;
    if (cur.open.indexOf(f) < 0) cur.open.push(f);
    files();
    if (other || src.value !== cur.files[f]) { src.value = cur.files[f]; $("editor").scrollTop = $("editor").scrollLeft = 0; }
    if (other && !("app.bold" in cur.files)) build(); else paint();
    if (line) goTo(line);
    if (cur.changed) save();
  }
  function useProject(p, quiet) {
    cur = p;
    settle(p);
    keep.set("at", p.id);
    sidebar(); files();
    src.value = cur.files[cur.file] || "";
    $("editor").scrollTop = $("editor").scrollLeft = 0;
    one.at = two.at = "";
    var r = build();
    if (!quiet) say('<b>' + esc(p.name) + '</b> <span class="dim">' + Object.keys(p.files).length + (Object.keys(p.files).length === 1 ? " file" : " files") + "</span>" + (r.ok ? "" : ' <span class="bad">' + r.errors.length + (r.errors.length === 1 ? " problem" : " problems") + "</span>"));
  }

  /* ---------------- Editor ---------------- */
  var src = $("src"), editor = $("editor"), LINE = 22, wide = 7.8, painted = [];
  function measure() {
    var probe = document.createElement("span");
    probe.textContent = "0".repeat(100);
    probe.style.cssText = "position:absolute;visibility:hidden;font:inherit";
    editor.append(probe);
    wide = probe.getBoundingClientRect().width / 100 || wide;
    probe.remove();
  }
  function where() {
    var before = src.value.slice(0, src.selectionStart), line = before.split("\n").length;
    return { line: line, before: before.slice(before.lastIndexOf("\n") + 1), after: src.value.slice(src.selectionStart).split("\n")[0] };
  }
  // Draws only the lines that differ from what is there.
  function paint() {
    var lines = colors(src.value), at = document.activeElement === src ? where().line : 0, bad = {};
    (last && last.errors || []).forEach(function (e) { if (e.file === cur.file) bad[e.line] = bad[e.line] || e.message; });
    var pre = $("paint"), gut = $("gutter");
    while (pre.children.length > lines.length) { pre.lastChild.remove(); gut.lastChild.remove(); painted.pop(); }
    lines.forEach(function (html, i) {
      var why = bad[i + 1], whole = "<span>" + (html || " ") + "</span>" + (why ? '<span class="why">' + esc(why) + "</span>" : "");
      if (!pre.children[i]) { pre.append(document.createElement("div")); gut.append(document.createElement("div")); gut.lastChild.textContent = i + 1; }
      if (painted[i] !== whole) { painted[i] = whole; pre.children[i].innerHTML = whole; pre.children[i].className = "line" + (why ? " bad" : ""); }
      gut.children[i].className = why ? "bad" : at === i + 1 ? "here" : "";
    });
    src.style.width = Math.max.apply(null, src.value.split("\n").map(function (l) { return l.length; })) * wide + 60 + "px";
    if (at) {
      var w = where(), x = w.before.length * wide;
      // The line numbers cover the left edge, so the caret may sit behind them.
      if (x < editor.scrollLeft) editor.scrollLeft = Math.max(0, x - 40);
      $("sbAt").textContent = "Line " + w.line + ", column " + (w.before.length + 1); }
  }
  function goTo(line) {
    var lines = src.value.split("\n"), start = lines.slice(0, line - 1).join("\n").length + (line > 1 ? 1 : 0);
    panel("code");
    src.focus();
    src.setSelectionRange(start, start + (lines[line - 1] || "").length);
    editor.scrollTop = Math.max(0, line * LINE - editor.clientHeight / 2);
    editor.scrollLeft = 0;
    paint();
  }
  // Types for you, in a way the browser's own undo understands.
  function put(from, to, text, a, b) {
    src.setSelectionRange(from, to);
    var done = false;
    try { done = text ? document.execCommand("insertText", false, text) : document.execCommand("delete"); } catch (e) {}
    if (!done) { src.setRangeText(text, from, to, "end"); typed(); }
    if (a !== undefined) src.setSelectionRange(a, b === undefined ? a : b);
  }
  var wait;
  function typed() {
    if (!cur.file) return;
    cur.files[cur.file] = src.value;
    cur.changed = true;
    paint();
    clearTimeout(wait);
    wait = setTimeout(function () { save(); build(); }, 180);
  }
  src.addEventListener("input", function (e) { typed(); hide(); if (e.inputType === "insertText" || e.inputType === "deleteContentBackward" && !$("offers").hidden) offer(); });
  ["keyup", "click", "focus"].forEach(function (k) { src.addEventListener(k, function () { paint(); }); });
  src.addEventListener("blur", function () { setTimeout(function () { $("offers").hidden = true; }, 120); });

  function tidy(all) {
    var n = 0;
    (all || [cur.file]).forEach(function (f) {
      var was = f === cur.file ? src.value : cur.files[f], now = call({ op: "format", text: was }).text;
      if (now === was) return;
      n++;
      if (f !== cur.file) { cur.files[f] = now; cur.changed = true; return; }
      var w = where(), top = editor.scrollTop;
      put(0, was.length, now);
      var lines = now.split("\n"), line = Math.min(w.line, lines.length);
      src.setSelectionRange.apply(src, [0, 0].map(function () { return lines.slice(0, line - 1).join("\n").length + (line > 1 ? 1 : 0) + Math.min(w.before.length, lines[line - 1].length); }));
      editor.scrollTop = top;
    });
    if (n) { clearTimeout(wait); save(); build(); }
    return n;
  }
  var leaving = false;
  src.addEventListener("keydown", function (e) {
    var box = $("offers"), mod = mac ? e.metaKey : e.ctrlKey, a = src.selectionStart, b = src.selectionEnd, v = src.value;
    if (!box.hidden) {
      var rows = [].slice.call(box.children), on = rows.findIndex(function (r) { return r.classList.contains("on"); });
      if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        e.preventDefault();
        rows[on].classList.remove("on");
        var next = rows[(on + (e.key === "ArrowDown" ? 1 : -1) + rows.length) % rows.length];
        next.classList.add("on"); next.scrollIntoView({ block: "nearest" });
        return;
      }
      if (e.key === "Enter" || e.key === "Tab") { e.preventDefault(); return take(rows[on]); }
      if (e.key === "Escape") { e.preventDefault(); box.hidden = true; return; }
    }
    if (e.key === "Escape") { leaving = true; return; }
    if (mod && e.key === "s") { e.preventDefault(); tidy(); return; }
    if (mod && e.key === "Enter") { e.preventDefault(); return command("check"); }
    var from = v.lastIndexOf("\n", a - 1) + 1, to = v.indexOf("\n", Math.max(a, b - 1));
    if (to < 0) to = v.length;
    if (mod && e.key === "/") {
      e.preventDefault();
      var block = v.slice(from, to).split("\n"), off = block.every(function (l) { return !l.trim() || /^\s*\/\//.test(l); });
      var text = block.map(function (l) { return !l.trim() ? l : off ? l.replace(/^(\s*)\/\/ ?/, "$1") : l.replace(/^(\s*)/, "$1// "); }).join("\n");
      return put(from, to, text, a === b ? Math.max(from, a + text.length - (to - from)) : from, from + text.length);
    }
    if (e.key === "Tab" && !leaving && !mod && !e.altKey) {
      e.preventDefault();
      var step = /[{}]\s*$|^\s{4}/m.test(v.slice(from, to)) && /^(fn|action|struct)/m.test(v.slice(0, a).split("\n").reverse().find(function (l) { return /^\S/.test(l); }) || "") ? "    " : "  ";
      if (a === b && !e.shiftKey) return put(a, b, step);
      var moved = v.slice(from, to).split("\n").map(function (l) { return e.shiftKey ? l.replace(new RegExp("^ {1," + step.length + "}"), "") : l && step + l; }).join("\n");
      return put(from, to, moved, a === b ? Math.max(from, a - (to - from - moved.length)) : from, a === b ? undefined : from + moved.length);
    }
    leaving = false;
    if (e.key === "Enter" && !mod && !e.shiftKey && !e.isComposing) {
      e.preventDefault();
      var w = where(), indent = /^\s*/.exec(w.before)[0], opens = /\{\s*$/.test(w.before), holds = /^\s*(app|page|hero|section|grid|row|column|card|list|table|tabs|select|dialog|menu|chart|if|else|each|component|data|collection|server)\b/.test(w.before);
      if (opens && /^\s*\}/.test(w.after)) return put(a, b, "\n" + indent + "    \n" + indent, a + indent.length + 5);
      put(a, b, "\n" + indent + (opens ? "    " : holds && !/^\s*(if|else)\b.*\{|\}/.test(w.before) && /^(app|page|component|dialog|data|collection|server|\s)/.test(w.before) ? "  " : ""));
    }
  });

  /* ---------------- What to type next, and what a word means ---------------- */
  function hide() { $("tip").hidden = true; }
  function offer() {
    var box = $("offers"), w = where(), part = /[\w-]*$/.exec(w.before)[0], lead = w.before.slice(0, w.before.length - part.length);
    box.hidden = true;
    if (/^[\w]/.test(w.after) || !part && !/\.$|\b(goto|theme|icon|to|from|of) "?$/.test(w.before)) return;
    var all = call({ op: "offers", main: mainOf(cur), files: cur.files, before: w.before });
    var seen = {}, low = part.toLowerCase();
    all = all.filter(function (o) { var k = o.label.toLowerCase(); if (seen[o.label] || k.indexOf(low) < 0 || o.label === part) return false; return seen[o.label] = true; });
    all.sort(function (x, y) { return (y.label.toLowerCase().indexOf(low) === 0) - (x.label.toLowerCase().indexOf(low) === 0); });
    if (part.length === 1 && low !== part || !all.length) if (!all.length) return;
    box.innerHTML = all.slice(0, 40).map(function (o, i) { return '<div role="option" class="' + (i ? "" : "on") + '" data-word="' + esc(o.label) + '" data-cut="' + part.length + '">' + esc(o.label) + "<small>" + esc(o.detail) + "</small></div>"; }).join("");
    box.hidden = false;
    var y = 16 + w.line * LINE, below = y - editor.scrollTop + box.offsetHeight < editor.clientHeight;
    box.style.top = (below ? y : Math.max(0, y - LINE - box.offsetHeight)) + "px";
    box.style.left = Math.max(0, Math.min(lead.length * wide, editor.scrollLeft + editor.clientWidth - box.offsetWidth - $("gutter").offsetWidth - 12)) + "px";
  }
  function take(row) {
    if (!row) return;
    var a = src.selectionStart, cut = +row.dataset.cut;
    put(a - cut, a, row.dataset.word);
    $("offers").hidden = true;
  }
  $("offers").addEventListener("mousedown", function (e) { e.preventDefault(); take(e.target.closest("[data-word]")); });
  var resting;
  src.addEventListener("mousemove", function (e) {
    hide();
    clearTimeout(resting);
    var x = e.offsetX, y = e.offsetY;
    resting = setTimeout(function () {
      var line = Math.floor((y - 16) / LINE), text = src.value.split("\n")[line], col = Math.floor(x / wide);
      if (text === undefined || col >= text.length || !$("offers").hidden || !/\w/.test(text[col] || "")) return;
      var says = call({ op: "explain", main: mainOf(cur), files: cur.files, before: text.slice(0, col), after: text.slice(col) });
      if (!says) return;
      var tip = $("tip");
      tip.textContent = says.text.replace(/```\w*\n?/g, "").trim();
      tip.hidden = false;
      tip.style.top = (y - editor.scrollTop > 90 ? 16 + line * LINE - tip.offsetHeight - 4 : 16 + (line + 1) * LINE + 4) + "px";
      tip.style.left = Math.max(0, Math.min(col * wide, editor.scrollLeft + editor.clientWidth - tip.offsetWidth - $("gutter").offsetWidth - 12)) + "px";
    }, 380);
  });
  src.addEventListener("mouseleave", function () { clearTimeout(resting); hide(); });

  /* ---------------- Terminal ---------------- */
  var body = $("termBody"), past = keep.get("past") || [], step = past.length;
  function say(html, cls) {
    var el = document.createElement("div");
    el.className = "tl";
    el.innerHTML = cls ? '<span class="' + cls + '">' + html + "</span>" : html;
    body.append(el);
    while (body.children.length > 800) body.firstChild.remove();
    body.scrollTop = body.scrollHeight;
    return el;
  }
  function problems(r) {
    r.errors.forEach(function (e) {
      say('<span class="bad">' + esc(e.kind) + '</span> <button data-go="' + esc(e.file) + '" data-line="' + e.line + '">' + esc(e.file) + ":" + e.line + "</button> " + esc(e.message));
      var line = (cur.files[e.file] || "").split("\n")[e.line - 1];
      if (line && line.trim()) say('<span class="dim">  ' + e.line + " |</span> " + colors(line)[0]);
    });
  }
  var pages = function (r) { return r.pages.length + (r.pages.length === 1 ? " page" : " pages"); };
  // BOLD Base says public where BOLD says everyone.
  function who(w) { return w === "public" ? "everyone" : w; }
  function pick(name) {
    if (!name) return cur.file;
    if (name in cur.files) return name;
    var near = names(cur).filter(function (f) { return f === name + ".bold" || f.endsWith("/" + name) || f.endsWith("/" + name + ".bold"); });
    if (near.length === 1) return near[0];
    throw new Error("there is no file named " + name + ". Type ls to see them all");
  }
  function valid(f) {
    f = f.replace(/^\.?\/+/, "");
    if (!/\.bold$/.test(f)) f += ".bold";
    if (!/^([\w-]+\/)*[\w-]+\.bold$/.test(f)) throw new Error("name files with letters, digits, - and _, such as pages/about.bold");
    return f;
  }
  function add(f, text) {
    f = valid(f);
    if (f in cur.files) throw new Error(f + " is there already");
    mark("new " + f);
    cur.files[f] = text === undefined ? starter(f) : text;
    cur.changed = true;
    save();
    openFile(f);
    build();
    return f;
  }
  function starter(f) {
    if (f === "app.bold") return 'app "' + cur.name.replace(/["{}\\]/g, "") + '"\n  theme gold\n\nstate count = 0\n\npage Home at "/" icon "home"\n  hero\n    title "' + cur.name.replace(/["{}\\]/g, "") + '"\n    subtitle "Written in BOLD."\n    button "Pressed {count} times" do count = count + 1\n';
    if (!("app.bold" in cur.files)) return 'import system\n\nfn main() {\n    system.print("Hello, World!")\n}\n';
    return "// Add this line to app.bold to use what is in here:\n// import \"" + f + "\"\n";
  }
  function addProject(name) {
    name = name.trim().slice(0, 40);
    if (!name) throw new Error('give it a name, such as: new "My App"');
    var id = name.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "app", n = 2, base = id;
    while (find(id)) id = base + "-" + n++;
    var p = { id: id, name: name, sub: "Yours", group: "yours", color: "linear-gradient(135deg,#d6d3e4,#8f8ba6)", mono: initials(name), files: {}, mine: true, changed: true };
    var was = cur;
    cur = p; p.files["app.bold"] = starter("app.bold"); cur = was;
    projects.push(p);
    settle(p);
    useProject(p);
    save();
  }
  function rename(from, to) {
    from = pick(from); to = valid(to);
    if (to in cur.files) throw new Error(to + " is there already");
    mark("mv " + from);
    cur.files[to] = cur.files[from];
    delete cur.files[from];
    // The other files import it by name.
    var n = 0;
    Object.keys(cur.files).forEach(function (f) {
      var dir = f.slice(0, f.lastIndexOf("/") + 1);
      cur.files[f] = cur.files[f].replace(/^import "([^"]+)"/gm, function (all, path) {
        var full = (dir + path).split("/").reduce(function (out, s) { if (s === "..") out.pop(); else if (s !== ".") out.push(s); return out; }, []).join("/");
        if (full !== from) return all;
        n++;
        var up = dir.split("/").filter(Boolean), t = to.split("/");
        while (up.length && t.length > 1 && up[0] === t[0]) { up.shift(); t.shift(); }
        return 'import "' + up.map(function () { return "../"; }).join("") + t.join("/") + '"';
      });
    });
    cur.open = cur.open.map(function (f) { return f === from ? to : f; });
    if (cur.file === from) cur.file = to;
    cur.changed = true;
    save(); openFile(cur.file); build();
    return "renamed to " + to + (n ? ", and updated " + n + (n === 1 ? " import" : " imports") : "");
  }
  function give(name, data, type) {
    var a = document.createElement("a");
    a.href = URL.createObjectURL(new Blob([data], { type: type }));
    a.download = name;
    a.click();
    setTimeout(function () { URL.revokeObjectURL(a.href); }, 1000);
  }
  // A plain zip file: everything stored, nothing squeezed.
  function zip(all) {
    var enc = new TextEncoder(), parts = [], list = [], at = 0, d = new Date();
    var time = d.getHours() << 11 | d.getMinutes() << 5 | d.getSeconds() >> 1, day = d.getFullYear() - 1980 << 9 | d.getMonth() + 1 << 5 | d.getDate();
    Object.keys(all).forEach(function (f) {
      var name = enc.encode(f), text = enc.encode(all[f]), crc = -1;
      for (var x of text) { crc ^= x; for (var k = 0; k < 8; k++) crc = crc >>> 1 ^ (crc & 1 ? 0xedb88320 : 0); }
      crc = ~crc >>> 0;
      var head = function (sig, more) { var b = new DataView(new ArrayBuffer(more ? 46 : 30)), o = more ? 2 : 0; b.setUint32(0, sig, true); if (more) b.setUint16(4, 20, true); b.setUint16(4 + o, 20, true); b.setUint16(6 + o, 0x800, true); b.setUint16(10 + o, time, true); b.setUint16(12 + o, day, true); b.setUint32(14 + o, crc, true); b.setUint32(18 + o, text.length, true); b.setUint32(22 + o, text.length, true); b.setUint16(26 + o, name.length, true); if (more) b.setUint32(42, at, true); return new Uint8Array(b.buffer); };
      list.push(head(0x02014b50, true), name);
      parts.push(head(0x04034b50), name, text);
      at += 30 + name.length + text.length;
    });
    var length = list.reduce(function (n, p) { return n + p.length; }, 0), end = new DataView(new ArrayBuffer(22)), n = Object.keys(all).length;
    end.setUint32(0, 0x06054b50, true); end.setUint16(8, n, true); end.setUint16(10, n, true); end.setUint32(12, length, true); end.setUint32(16, at, true);
    return new Blob(parts.concat(list, [new Uint8Array(end.buffer)]), { type: "application/zip" });
  }
  var VERSES = [
    '"Whatever you do, work at it with all your heart, as working for the Lord." Colossians 3:23',
    '"Unless the Lord builds the house, the builders labor in vain." Psalm 127:1',
    '"Commit to the Lord whatever you do, and he will establish your plans." Proverbs 16:3',
    '"Let all things be done decently and in order." 1 Corinthians 14:40',
    '"Do you see someone skilled in their work? They will serve before kings." Proverbs 22:29',
  ], verse = 0;

  // Each command: what to type, what it does, and the doing.
  var COMMANDS = {
    check: ["check [file]", "Say whether it compiles", function (a) {
      var r = compile(cur, a[0] ? pick(a[0]) : mainOf(cur));
      if (!r.ok) return problems(r);
      say('<span class="ok">ok</span>    ' + esc(r.main) + " compiles clean" + (r.pages ? " (" + pages(r) + ")" : "") + " in " + ms(r.ms));
    }],
    run: ["run [file]", "Run a program and print what it says", function (a) {
      var f = a[0] ? pick(a[0]) : mainOf(cur), r = compile(cur, f);
      if (r.kind === "app") { if (!r.ok) return problems(r); say(esc(f) + " is an app, so it is running in the preview."); return panel("view"); }
      if (r.output) say(esc(r.output.replace(/\n$/, "")));
      if (!r.ok) return problems(r);
      say(esc(f) + " finished in " + ms(r.ms), "dim");
    }],
    build: ["build", "Make the finished page, ready to put online", async function () {
      var r = compile(cur, mainOf(cur), true);
      if (!r.ok) return problems(r);
      if (r.kind !== "app") return say("A program has no page to build. Use <b>run</b>.");
      var gz = await new Response(new Blob([r.html]).stream().pipeThrough(new CompressionStream("gzip"))).arrayBuffer();
      say('<span class="ok">ok</span>    built "' + esc(r.name) + '", ' + pages(r) + " in " + ms(r.ms));
      var line = say('<span class="dim">out</span>   index.html, ' + size(r.html.length) + " (" + size(gz.byteLength) + ' over the network) <button>Download index.html</button>');
      line.querySelector("button").onclick = function () { give("index.html", r.html, "text/html"); };
    }],
    dev: ["dev [--live]", "Use the stand-in for BOLD Base, or the real one", function (a) {
      var on = a.indexOf("--live") >= 0;
      if (on) { var r = compile(cur, mainOf(cur), true); if (!r.ok) return problems(r); if (!r.key) return say("This app has no base line, so there is nothing to connect to."); }
      cur.live = on;
      build();
      say(on ? "The preview now talks to your real BOLD Base. <b>dev</b> goes back to the stand-in." : "The preview rebuilds as you type. Accounts and shared data come from a stand-in in this browser.");
    }],
    fmt: ["fmt", "Tidy every file", function () { var n = tidy(names(cur)); say(n ? "tidied " + n + (n === 1 ? " file" : " files") : "everything is tidy already"); }],
    base: ["base", "List what this app keeps in BOLD Base", function (a) {
      if (a[0] === "push") return say("Setting up the real database takes a secret key, and a secret key never belongs in a web page. Export the project and run this in a terminal of your own:\n<b>BOLD_BASE_SECRET=bb_sk_... bld base push app.bold</b>");
      var r = compile(cur, mainOf(cur));
      if (!r.ok) return problems(r);
      if (!r.collections || !r.collections.length) return say("This app keeps nothing in BOLD Base.");
      r.collections.forEach(function (c) { say('<span class="cmd"><b>' + esc(c.name) + "</b> of " + esc(c.item) + '</span><span class="dim">read ' + who(c.read) + ", write " + who(c.write) + ", " + (world(cur).base.records || []).filter(function (x) { return x.collection === c.name; }).length + " in the stand-in</span>"); });
    }],
    data: ["data clear", "Forget what this app has stored here", function (a) {
      var w = world(cur), size = JSON.stringify([w.boxes, w.data, w.base]).length;
      if (a[0] !== "clear") return say("This app has stored " + (size < 30 ? "nothing" : (size / 1024).toFixed(1) + " KB") + " in this browser. <b>data clear</b> removes it.");
      keep.drop("world:" + cur.id);
      delete worlds[cur.id];
      full = false;
      if (cur.sample) world(cur);
      build();
      say(cur.sample ? "Back to the sample data." : "Cleared. The app starts empty.");
    }],
    projects: ["projects", "List the projects", function () { projects.forEach(function (p) { say('<button data-use="' + p.id + '">' + p.id + '</button> <span class="dim">' + esc(p.sub) + "</span>"); }); }],
    use: ["use <project>", "Open a project", function (a) {
      var q = a.join(" ").toLowerCase(), p = find(q) || projects.find(function (p) { return p.name.toLowerCase() === q; }) || projects.find(function (p) { return p.id.indexOf(q) === 0; });
      if (!q || !p) throw new Error("there is no project named " + (q || "that") + ". Type projects to see them all");
      useProject(p);
    }],
    new: ['new about.bold | "My App"', "Make a file, or a project", function (a) {
      if (/\.bold$/.test(a[0] || "")) return say("made " + esc(add(a[0])));
      addProject(a.join(" "));
    }],
    ls: ["ls", "List the files", function () { names(cur).forEach(function (f) { say('<button data-go="' + esc(f) + '">' + esc(f) + '</button> <span class="dim">' + cur.files[f].split("\n").length + " lines</span>"); }); }],
    cat: ["cat <file>", "Print a file", function (a) { colors(cur.files[pick(a[0])].replace(/\n$/, "")).forEach(function (l) { say(l || " "); }); }],
    edit: ["edit <file>", "Open a file", function (a) { openFile(pick(a[0])); src.focus(); }],
    mv: ["mv <file> <name>", "Rename a file, and the imports of it", function (a) { if (a.length < 2) throw new Error("say which file, then its new name: mv cards.bold parts/cards.bold"); say(rename(a[0], a[1])); }],
    rm: ["rm <file>", "Remove a file, or a project of yours", function (a) {
      if (!a[0]) throw new Error("say which one: rm about.bold");
      var p = find(a.join(" "));
      if (p && p.mine) {
        bin.push({ what: "rm " + p.id, project: p });
        projects.splice(projects.indexOf(p), 1);
        if (p === cur) useProject(projects[0], true); else sidebar();
        save();
        return say("removed " + esc(p.name) + ". <b>undo</b> brings it back.");
      }
      if (p) throw new Error(p.name + " is a starter project, so it stays. reset puts it back as it was");
      var f = pick(a[0]);
      if (Object.keys(cur.files).length === 1) throw new Error("that is the only file here");
      mark("rm " + f);
      delete cur.files[f];
      cur.changed = true;
      settle(cur); save(); openFile(cur.file); src.value = cur.files[cur.file]; build();
      say("removed " + esc(f) + ". <b>undo</b> brings it back.");
    }],
    undo: ["undo", "Take back the last rm, mv, new or reset", function () {
      var b = bin.pop();
      if (!b) return say("There is nothing to take back. In the editor, use " + MOD + "Z.");
      if (b.project) { projects.push(b.project); save(); return useProject(b.project); }
      var p = find(b.id);
      Object.assign(p, { files: b.files, file: b.file, open: b.open, changed: b.changed });
      save(); useProject(p, true);
      say("took back " + esc(b.what));
    }],
    reset: ["reset", "Put a starter project back as it was", function () {
      var p = START.find(function (p) { return p.id === cur.id; });
      if (!p) throw new Error("this project is yours, so there is nothing to go back to");
      mark("reset");
      Object.assign(cur, { files: Object.assign({}, p.files), changed: false, open: null });
      settle(cur); save(); useProject(cur, true);
      say(esc(cur.name) + " is as it was at the start. <b>undo</b> brings your version back.");
    }],
    export: ["export", "Download the project's files as a zip", function () {
      give(cur.id + ".zip", zip(Object.assign({}, cur.files)), "application/zip");
      say("saved " + cur.id + ".zip, " + Object.keys(cur.files).length + " files. Work on them anywhere with <b>bld dev app.bold</b>.");
    }],
    import: ["import", "Add .bold files from this computer", function () { $("pickFiles").click(); }],
    status: ["status", "The project at a glance", function () {
      var lines = names(cur).reduce(function (n, f) { return n + cur.files[f].split("\n").length; }, 0), r = compile(cur, mainOf(cur));
      say("<b>" + esc(cur.name) + "</b>: " + Object.keys(cur.files).length + " files, " + lines + " lines, " + (r.ok ? '<span class="ok">compiles</span> in ' + ms(r.ms) : '<span class="bad">' + r.errors.length + " to fix</span>") + (cur.mine ? "" : cur.changed ? ", changed by you" : ", as it came"));
    }],
    deploy: ["deploy", "How to put it online", function () { say("BOLD Code does not publish anything by itself. <b>build</b> gives you one index.html that is the whole app: put it on BOLD Host, or on any web host."); }],
    verse: ["verse", "Something to build on", function () { say(esc(VERSES[Math.floor(Math.random() * VERSES.length)]), "p"); }],
    version: ["version", "Which BOLD this is", function () { say("bld " + VERSION); }],
    clear: ["clear", "Empty this terminal", function () { body.innerHTML = ""; }],
    help: ["help", "Everything you can type", function () {
      Object.keys(COMMANDS).forEach(function (k) { say('<span class="cmd"><b>' + esc(COMMANDS[k][0]) + '</b></span><span class="dim">' + COMMANDS[k][1] + "</span>"); });
      say(MOD + "S tidies the file, " + MOD + "/ turns lines into notes, and " + MOD + "Enter checks the app. Commands also work with bld in front.", "dim");
    }],
  };
  function command(text) {
    say('<span class="p">' + esc(cur.id) + " &#10095;</span> " + esc(text));
    var parts = (text.match(/"[^"]*"|\S+/g) || []).map(function (w) { return w.replace(/^"|"$/g, ""); });
    if (parts[0] === "bld") parts.shift();
    if (!parts.length) return;
    clearTimeout(wait);
    if (cur.file && src.value !== cur.files[cur.file]) { cur.files[cur.file] = src.value; }
    var c = Object.prototype.hasOwnProperty.call(COMMANDS, parts[0]) && COMMANDS[parts[0]];
    if (!c) {
      var near = Object.keys(COMMANDS).find(function (k) { return k[0] === parts[0][0] && Math.abs(k.length - parts[0].length) < 3 && k.slice(0, 2) === parts[0].slice(0, 2); });
      return say("There is no command " + esc(parts[0]) + ". " + (near ? "Did you mean <b>" + near + "</b>?" : "Type <b>help</b> to see them all."));
    }
    return Promise.resolve().then(function () { return c[2](parts.slice(1)); }).catch(function (e) { say('<span class="bad">error</span> ' + esc(e.message)); });
  }
  $("termInput").addEventListener("keydown", function (e) {
    var el = this;
    if (e.key === "Enter" && el.value.trim()) {
      var text = el.value.trim();
      el.value = "";
      if (past[past.length - 1] !== text) past.push(text);
      past = past.slice(-100); step = past.length;
      keep.set("past", past);
      command(text);
    } else if (e.key === "ArrowUp" || e.key === "ArrowDown") {
      e.preventDefault();
      step = Math.max(0, Math.min(past.length, step + (e.key === "ArrowUp" ? -1 : 1)));
      el.value = past[step] || "";
    } else if (e.key === "Tab" && el.value && !e.shiftKey) {
      var words = el.value.split(" "), end = words.pop(), first = !words.filter(function (w) { return w && w !== "bld"; }).length;
      var all = (first ? Object.keys(COMMANDS) : names(cur).concat(projects.map(function (p) { return p.id; }))).filter(function (w) { return w.indexOf(end) === 0; });
      if (!all.length) return;
      e.preventDefault();
      if (all.length === 1) el.value = words.concat(all[0]).join(" ") + " ";
      else say(all.map(esc).join("   "), "dim");
    }
  });
  body.addEventListener("click", function (e) {
    var b = e.target.closest("[data-go],[data-use]");
    if (b && b.dataset.go) openFile(b.dataset.go, +b.dataset.line || 0);
    else if (b) useProject(find(b.dataset.use));
    else if (!String(getSelection())) $("termInput").focus({ preventScroll: true });
  });

  /* ---------------- Clicks ---------------- */
  function question(title, text, value, then) {
    $("askTitle").textContent = title;
    $("askText").textContent = text;
    $("askInput").value = value;
    $("ask").returnValue = "";
    $("ask").showModal();
    $("askInput").select();
    $("ask").onclose = function () {
      if ($("ask").returnValue !== "yes" || !$("askInput").value.trim()) return;
      try { then($("askInput").value.trim()); } catch (e) { say('<span class="bad">error</span> ' + esc(e.message)); }
    };
  }
  $("askNo").onclick = function () { $("ask").close(""); };
  $("projects").addEventListener("click", function (e) {
    var p = e.target.closest("[data-project]");
    if (p) { useProject(find(p.dataset.project)); if (innerWidth <= 760) panel("code"); }
    else if (e.target.closest(".add-proj")) question("New project", "It starts with a small app that works, and is kept in this browser.", "My App", addProject);
  });
  $("searchBox").addEventListener("input", sidebar);
  $("tabs").addEventListener("click", function (e) {
    var x = e.target.closest("[data-close]"), t = e.target.closest("[data-file]");
    if (x) {
      var at = cur.open.indexOf(x.dataset.close);
      cur.open.splice(at, 1);
      openFile(cur.file === x.dataset.close ? cur.open[Math.max(0, at - 1)] : cur.file);
    } else if (t) openFile(t.dataset.file);
  });
  $("filetree").addEventListener("click", function (e) {
    var f = e.target.closest("[data-file]"), d = e.target.closest("[data-do]");
    if (f) openFile(f.dataset.file);
    else if (d && d.dataset.do === "new") question("New file", "Folders are fine too, such as pages/about.bold.", "about.bold", add);
    else if (d) question("Rename " + cur.file, "Files that import it are updated.", cur.file, function (to) { say(rename(cur.file, to)); });
  });
  $("pickFiles").addEventListener("change", async function () {
    for (var f of this.files) {
      try { say("added " + esc(add(f.name.replace(/[^\w.-]/g, "-"), await f.text()))); } catch (e) { say('<span class="bad">error</span> ' + esc(e.message)); }
    }
    this.value = "";
  });
  $("sbState").onclick = function () { if (last && last.errors[0]) openFile(last.errors[0].file, last.errors[0].line); };
  $("download").onclick = function () { panel("terminal"); command("build"); };
  function press(id, on) { $(id).setAttribute("aria-pressed", String(on)); }
  $("two").onclick = function () {
    var on = $("out2").hidden;
    $("out2").hidden = !on;
    press("two", on);
    if (on && last && last.ok) two.show(last.html, { main: last.main, files: Object.assign({}, cur.files) }, world(cur));
  };
  $("phone").onclick = function () { press("phone", $("screens").classList.toggle("phone")); };
  function panel(name) {
    $("app").dataset.show = name;
    [].forEach.call($("switch").children, function (b) { b.setAttribute("aria-pressed", String(b.dataset.to === name)); });
    if (name === "code") measure();
  }
  $("switch").addEventListener("click", function (e) { var b = e.target.closest("[data-to]"); if (b) panel(b.dataset.to); });

  /* ---------------- Sizes ---------------- */
  function drag(id, name, on, min, max, get) {
    var bar = $(id), root = $("main"), set = function (n) { n = Math.max(min, Math.min(max(), n)); root.style.setProperty(name, n + "px"); keep.set(name, n); };
    var was = keep.get(name);
    if (was) root.style.setProperty(name, Math.min(was, max()) + "px");
    bar.addEventListener("pointerdown", function (e) {
      e.preventDefault();
      bar.setPointerCapture(e.pointerId);
      bar.classList.add("on");
      document.querySelectorAll("iframe").forEach(function (f) { f.style.pointerEvents = "none"; });
      bar.onpointermove = function (e) { set(on(e)); };
      bar.onpointerup = bar.onpointercancel = function () { bar.onpointermove = null; bar.classList.remove("on"); document.querySelectorAll("iframe").forEach(function (f) { f.style.pointerEvents = ""; }); };
    });
    bar.addEventListener("keydown", function (e) {
      var d = { ArrowLeft: 24, ArrowUp: 24, ArrowRight: -24, ArrowDown: -24 }[e.key];
      if (d) { e.preventDefault(); set(get() + d); }
    });
  }
  drag("dragView", "--view", function (e) { return innerWidth - e.clientX; }, 300, function () { return innerWidth - 620; }, function () { return document.querySelector(".view").offsetWidth; });
  drag("dragTerm", "--term", function (e) { return document.querySelector(".work").getBoundingClientRect().bottom - e.clientY; }, 110, function () { return innerHeight - 260; }, function () { return document.querySelector(".terminal").offsetHeight; });

  /* ---------------- Clock and verses ---------------- */
  function tick() { $("clock").textContent = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }); }
  tick(); setInterval(tick, 15000);
  setInterval(function () { verse = (verse + 1) % VERSES.length; $("verseBar").textContent = VERSES[verse]; }, 12000);

  /* ---------------- Start ---------------- */
  $("version").textContent = "BOLD " + VERSION;
  $("termVersion").textContent = "bld " + VERSION;
  measure();
  panel("code");
  say('<b>BOLD CODE</b> <span class="dim">with the real compiler, bld ' + VERSION + ', running in this page</span>');
  useProject(cur, true);
  if (last.ok && last.kind === "app") say('<span class="ok">ok</span>    built "' + esc(last.name) + '", ' + pages(last) + " in " + ms(last.ms) + ". Change something and watch the preview.");
  else problems(last);
  // The other projects, so their dots tell the truth.
  setTimeout(function () { projects.forEach(function (p) { if (p !== cur) p.bad = compile(p, mainOf(p)).errors.length; }); dots(); }, 60);
}
