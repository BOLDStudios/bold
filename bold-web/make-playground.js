// Builds bold-playground.html by embedding the real BOLD compiler: the same
// Rust code as bld, as WebAssembly (bld.wasm, rebuilt by build-wasm.sh).
"use strict";
const fs = require("fs");
const zlib = require("zlib");

const loader = require("./bld-web.js").load.toString();
const live = fs.readFileSync(__dirname + "/live.js", "utf8").replace(/<\/script/gi, "<\\/script");
const wasm = zlib.gzipSync(fs.readFileSync(__dirname + "/bld.wasm"), { level: 9 }).toString("base64");

const example = f => fs.readFileSync(__dirname + "/" + f, "utf8");
const one = f => ({ files: { "app.bold": example(f) } });
const folder = (dir, sample) => ({
  files: Object.fromEntries(fs.readdirSync(__dirname + "/" + dir).filter(f => f.endsWith(".bold")).map(f => [f, example(dir + "/" + f)])),
  sample: sample && JSON.parse(example(dir + "/" + sample)),
});
const EXAMPLES = {
  "BOLD Social: accounts and a live feed (app)": folder("examples/social", "app.sample.json"),
  "Studio dashboard (app)": one("examples/studio.bold"),
  "Community room, for two people (app)": one("workspace/galileyo/app.bold"),
  "Giving ledger with a chart (app)": one("workspace/bold-foundation/app.bold"),
  "Social feed on one device (app)": one("examples/feed.bold"),
  "Shared wall with a server (app)": one("examples/wall.bold"),
  "Live pipeline (app)": one("examples/pipeline.bold"),
  "Live data from a server (app)": one("examples/live-data.bold"),
  "His Glory Music (app)": one("examples/his-glory.bold"),
  "Structs and functions (program)": one("../bld/examples/bonus.bold"),
  "Lists and text (program)": one("../bld/examples/lists.bold"),
};
// Safe inside a <script> tag.
const inline = v => JSON.stringify(v).replace(/</g, "\\u003c");

const html = `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>BOLD Playground | Write BOLD, see it live</title>
<meta name="description" content="The official BOLD playground by BOLD Studios. Write BOLD on the left, watch your app build live on the right.">
<style>
:root{--bg:#08080c;--bg2:#0c0c12;--panel:#101018;--line:rgba(255,255,255,.07);--text:#eceaf2;--dim:#9a97a8;--faint:#605d70;--gold:#d9a94b;--gold2:#f0c975;--mono:"SF Mono",ui-monospace,Menlo,Consolas,monospace;--sans:-apple-system,BlinkMacSystemFont,"SF Pro Display","Segoe UI",Inter,sans-serif}
*{margin:0;padding:0;box-sizing:border-box}
html,body{height:100%}
body{font-family:var(--sans);background:var(--bg);color:var(--text);overflow:hidden;-webkit-font-smoothing:antialiased}
.top{display:flex;align-items:center;gap:16px;height:52px;padding:0 20px;border-bottom:1px solid var(--line);background:linear-gradient(180deg,#101017,#0b0b10)}
.wordmark{font-weight:800;letter-spacing:.14em;font-size:13px}
.wordmark b{background:linear-gradient(120deg,var(--gold2),var(--gold));-webkit-background-clip:text;background-clip:text;color:transparent}
.wordmark span{font-weight:300;color:var(--dim)}
.tabs{display:flex;gap:4px;margin-left:14px}
.tab{font-size:12px;color:var(--dim);padding:7px 16px;border-radius:9px;cursor:pointer;border:1px solid transparent}
.tab.on{color:var(--gold2);background:rgba(217,169,75,.12);border-color:rgba(217,169,75,.3)}
.top .grow{flex:1}
.status{font-size:11px;color:var(--faint)}
.status .ok{color:#4ade80}.status .err{color:#fb7185}
.wrap{display:grid;grid-template-columns:1fr 1fr;height:calc(100vh - 52px - 30px)}
.pane{display:flex;flex-direction:column;min-width:0;min-height:0}
.pane-head{font-size:10px;letter-spacing:.2em;font-weight:700;color:var(--faint);padding:0 18px;height:40px;line-height:40px;flex:none;border-bottom:1px solid var(--line);background:var(--bg2)}
.edit{flex:1;min-height:0;overflow:auto;position:relative;background:var(--bg)}
.edit pre,.edit textarea{font:13px/1.8 var(--mono);font-variant-ligatures:none;tab-size:4;padding:18px 22px 60px;margin:0;white-space:pre;letter-spacing:0}
.edit pre{pointer-events:none;min-height:100%;width:max-content;min-width:100%}
.edit textarea{position:absolute;inset:0;width:100%;height:100%;border:0;outline:0;resize:none;overflow:hidden;background:none;color:transparent;caret-color:var(--gold2)}
.edit textarea::selection{background:rgba(217,169,75,.28)}
.edit .k{color:var(--gold2);font-weight:600}.edit .s{color:#9ce8b1}.edit .c{color:#7d7a92;font-style:italic}.edit .fn{color:#60a5fa}.edit .at{color:#c084fc}.edit .n{color:#f2a3b3}
.edit .bad{text-decoration:underline wavy #fb7185;text-underline-offset:4px}
.files{display:flex;gap:2px;padding:0 12px;border-bottom:1px solid var(--line);background:var(--bg2);overflow-x:auto;flex:none}
.files[hidden]{display:none}
.files button{background:none;border:0;border-bottom:2px solid transparent;color:var(--dim);font:12px var(--mono);padding:9px 12px;cursor:pointer}
.files button[aria-selected=true]{color:var(--gold2);border-color:var(--gold)}
.files button.bad{color:#fb7185}
.chip{float:right;margin:8px 0 0 6px;background:none;border:1px solid var(--line);border-radius:7px;color:var(--dim);font:600 11px var(--sans);letter-spacing:0;padding:4px 10px;cursor:pointer}
.chip[aria-pressed=true]{color:var(--gold2);background:rgba(217,169,75,.12);border-color:rgba(217,169,75,.3)}
.chip:disabled{opacity:.4;cursor:default}
.preview{flex:1;border-left:1px solid var(--line);background:#000}
.screens{display:flex;gap:1px;flex:1;min-height:0}
.preview iframe{flex:1;min-width:0;width:100%;height:100%;border:0;background:#0a0a0f}
.preview iframe[hidden]{display:none}
.docs{display:none;overflow-y:auto;height:calc(100vh - 52px - 30px);padding:44px 8vw 80px;line-height:1.75}
.docs.on{display:block}
.wrap.off{display:none}
.docs h1{font-size:34px;letter-spacing:-.01em;margin-bottom:6px}
.docs h1 b{background:linear-gradient(120deg,var(--gold2),var(--gold));-webkit-background-clip:text;background-clip:text;color:transparent}
.docs .lead{color:var(--dim);font-size:16px;max-width:680px}
.docs h2{font-size:20px;margin:44px 0 12px;color:var(--gold2)}
.docs p{color:var(--dim);max-width:720px;margin:10px 0;font-size:14.5px}
.docs pre{background:var(--panel);border:1px solid var(--line);border-radius:14px;padding:18px 22px;font-family:var(--mono);font-size:12.5px;line-height:1.8;margin:16px 0;overflow-x:auto;max-width:720px;color:#cfcbe0}
.docs code{color:var(--gold2)}
.docs table{border-collapse:collapse;margin:16px 0;font-size:13px;max-width:720px}
.docs td,.docs th{border:1px solid var(--line);padding:9px 14px;text-align:left}
.docs th{color:var(--gold2);font-weight:600;background:var(--panel)}
.docs td{color:var(--dim)}
.docs td code{font-family:var(--mono);font-size:12px}
.pane-head select{float:right;margin-top:6px;background:var(--panel);color:var(--text);border:1px solid var(--line);border-radius:7px;padding:4px 8px;font:12px var(--sans);letter-spacing:0}
.problems{max-height:34%;overflow-y:auto;border-top:1px solid rgba(251,113,133,.35);background:rgba(251,113,133,.06);font:12.5px/1.6 var(--mono);padding:10px 22px;color:#fda4af}
.problems[hidden]{display:none}
.problems button{display:block;width:100%;background:none;border:0;color:inherit;font:inherit;text-align:left;cursor:pointer;padding:3px 0}
.problems button:hover{color:#fff}
.problems b{color:var(--gold2);font-weight:600}
.foot{height:30px;display:flex;align-items:center;justify-content:center;gap:8px;font-size:10.5px;color:var(--faint);border-top:1px solid var(--line)}
.foot a{color:var(--gold);text-decoration:none}
@media(max-width:860px){.wrap{grid-template-columns:1fr;grid-template-rows:1fr 1fr}.preview{border-left:0;border-top:1px solid var(--line)}}
</style>
</head>
<body>
<div class="top">
  <div class="wordmark"><b>BOLD</b> <span>PLAYGROUND</span></div>
  <div class="tabs">
    <div class="tab on" data-view="play">Playground</div>
    <div class="tab" data-view="learn">Learn BOLD</div>
  </div>
  <div class="grow"></div>
  <div class="status" id="status" role="status">starting...</div>
</div>

<div class="wrap" id="playView">
  <div class="pane">
    <div class="pane-head">SOURCE <select id="pick" aria-label="Load an example"></select></div>
    <div class="files" id="files" role="tablist" aria-label="Files" hidden></div>
    <div class="edit" id="edit"><pre id="paint" aria-hidden="true"></pre><textarea id="src" spellcheck="false" autocapitalize="off" autocomplete="off" wrap="off" aria-label="BOLD source. Press Escape, then Tab, to leave the editor."></textarea></div>
    <div class="problems" id="problems" role="status" hidden></div>
  </div>
  <div class="pane preview">
    <div class="pane-head">LIVE PREVIEW &#183; built by bld in your browser <button class="chip" id="two" aria-pressed="false" title="Two people using the app side by side">Two people</button></div>
    <div class="screens"><iframe id="out" title="BOLD live preview" sandbox="allow-scripts allow-popups allow-forms allow-modals"></iframe><iframe id="out2" title="BOLD live preview, second person" sandbox="allow-scripts allow-popups allow-forms allow-modals" hidden></iframe></div>
  </div>
</div>

<div class="docs" id="learnView">
  <h1>Learn <b>BOLD</b> in ten minutes</h1>
  <p class="lead">BOLD is the in-house programming language of BOLD Ventures. This playground runs the real compiler, so everything here behaves exactly as it does in your terminal. You describe the app in plain, ordered words, and the compiler builds it with the BOLD design system.</p>

  <h2>1. Every app starts with a name</h2>
  <pre><code>app</code> "My First App"
  <code>theme</code> gold</pre>
  <p>Themes available today: gold, midnight, ember, and light. Each one ships with a complete, matched design system so your app looks world class before you write a second line.</p>

  <h2>2. Pages are the rooms of your house</h2>
  <pre><code>page</code> Home <code>at</code> "/"
  <code>hero</code>
    <code>title</code> "Welcome"
    <code>subtitle</code> "It is good that you are here."
    <code>button</code> "Get Started" <code>goto</code> About

<code>page</code> About <code>at</code> "/about"
  <code>text</code> "Tell your story here."</pre>
  <p>Indentation is structure. Children sit two spaces inside their parent, the same way an outline works on paper. Buttons navigate with goto followed by a page name, and the compiler wires the routing for you.</p>

  <h2>3. The elements</h2>
  <table>
    <tr><th>Element</th><th>What it does</th></tr>
    <tr><td><code>hero</code></td><td>The opening statement of a page. Holds title, subtitle, button.</td></tr>
    <tr><td><code>title / subtitle / heading / text</code></td><td>Typography, largest to smallest.</td></tr>
    <tr><td><code>button "Label" goto Page</code></td><td>A call to action that navigates.</td></tr>
    <tr><td><code>section "Label"</code></td><td>A titled block of content.</td></tr>
    <tr><td><code>grid 3</code></td><td>A responsive grid. Put cards inside, or pull from data.</td></tr>
    <tr><td><code>card "Title" "Text"</code></td><td>A beautiful content card.</td></tr>
    <tr><td><code>row</code> + <code>stat "Label" "Value"</code></td><td>A row of headline numbers.</td></tr>
    <tr><td><code>list</code> + <code>item "Text"</code></td><td>A clean list.</td></tr>
    <tr><td><code>cta "Label" goto Page</code></td><td>A centered closing call to action.</td></tr>
    <tr><td><code>verse "Words" "Reference"</code></td><td>Scripture, honored with its own design.</td></tr>
    <tr><td><code>image "url" "alt text"</code></td><td>A rounded, responsive image.</td></tr>
    <tr><td><code>spacer 40</code></td><td>Breathing room, in pixels.</td></tr>
    <tr><td><code>input "Label" bind name</code></td><td>A text field that fills a state. Add <code>do action()</code> to run on Enter.</td></tr>
    <tr><td><code>area "Label" bind note</code></td><td>A larger text field.</td></tr>
    <tr><td><code>check "Label" bind done</code></td><td>A checkbox for a true or false state.</td></tr>
    <tr><td><code>select "Label" bind choice</code> + <code>option "Text"</code></td><td>A dropdown that fills a state with the chosen option.</td></tr>
    <tr><td><code>column</code></td><td>Stacks what is under it. Put one beside an avatar inside a row.</td></tr>
    <tr><td><code>avatar "Name"</code></td><td>A round badge with the name's initials, or a picture if you add its address.</td></tr>
    <tr><td><code>badge "Text"</code> / <code>divider</code></td><td>A small label, and a thin line between sections.</td></tr>
    <tr><td><code>icon "heart"</code></td><td>One of 58 built-in line icons. Buttons and links take one too: <code>button "Like" icon "heart"</code>.</td></tr>
    <tr><td><code>tabs "Label" bind choice</code> + <code>option "Text"</code></td><td>A row of choices where one is on. The arrow keys move between them.</td></tr>
    <tr><td><code>table "Name" "Email"</code> + <code>line "..." "..."</code></td><td>A table. The first line names the columns, each line under it is a row.</td></tr>
    <tr><td><code>dialog "Title" bind showing</code></td><td>A window over the page, open while its state is true.</td></tr>
    <tr><td><code>menu "More" icon "more"</code></td><td>A button that opens a list. Put buttons and links under it.</td></tr>
    <tr><td><code>chart "Title" bars</code> or <code>trend</code> + <code>point "Mon" at 12</code></td><td>A chart. It scales itself, shows values under the pointer and reads them to a screen reader.</td></tr>
    <tr><td><code>progress "Goal" at part of whole</code></td><td>A bar that fills up.</td></tr>
    <tr><td><code>photo "Add a photo" bind picture</code></td><td>Picks a photo, or takes one on a phone, and makes it small enough to share.</td></tr>
    <tr><td><code>video "address" "Title"</code></td><td>A film in BOLD's own player. Add <code>poster</code>, <code>captions</code>, <code>loop</code>, or <code>auto</code> to play by itself.</td></tr>
    <tr><td><code>audio "address" "Title" "By"</code></td><td>A song or a talk. It goes on in a small bar while people look around.</td></tr>
    <tr><td><code>gallery 4</code> + <code>image "..." "..."</code></td><td>Pictures laid out together. Press one and it fills the screen.</td></tr>
    <tr><td><code>search "Search" "Find people"</code> + <code>result "Ada" goto Person("ada")</code></td><td>Finds pages and anything else you list, with Command or Ctrl and K.</td></tr>
    <tr><td><code>reached do more feed</code></td><td>Runs when a person scrolls to it, so a feed grows by itself.</td></tr>
    <tr><td><code>skeleton 3</code></td><td>Shimmering shapes to show while something loads.</td></tr>
  </table>
  <p>A few words adjust how an element sits or reads: <code>row spread</code>, <code>row top</code>, <code>row tight</code>, <code>text "..." small</code>, <code>text "..." strong</code>, <code>button "..." small</code>, <code>quiet</code> for a lighter button, <code>plain</code> for one with no outline, and <code>round</code> for a button that shows only its icon. <code>page Home at "/" narrow</code> makes one slim column, for a feed. <code>card "..." reveal</code> comes into view as people scroll to it.</p>
  <p><code>app "Name" icon "heart" installable</code> makes it an app for phones and computers that opens without a connection. <code>bld build</code> writes what that needs next to the page.</p>

  <h2>4. Data lives in one place</h2>
  <pre><code>data</code> ventures
  <code>item</code> "BOLD Studios" "Creative and platform builds"
  <code>item</code> "BOLD Social"  "The flagship consumer app"

<code>page</code> Home <code>at</code> "/"
  <code>grid</code> 3 <code>from</code> ventures</pre>
  <p>Declare data once, render it anywhere with from. Change the data, and every grid and list that uses it updates on the next build.</p>

  <h2>5. State brings it to life</h2>
  <pre><code>state</code> count = 0
<code>derive</code> double = count * 2

<code>page</code> Home <code>at</code> "/"
  <code>text</code> "{count} doubled is {double}"
  <code>button</code> "Add one" <code>do</code> count = count + 1
  <code>button</code> "Reset" <code>disabled</code> count == 0 <code>do</code> count = 0</pre>
  <p>A state is a value that can change. Put it in any text with braces, and that text stays right by itself. A derive is worked out from other values and never needs updating by hand.</p>

  <h2>6. Actions, conditions and lists</h2>
  <pre><code>struct</code> Todo { id: Int, text: String, done: Bool }

<code>state</code> todos: [Todo] = []
<code>state</code> draft = ""

<code>action</code> add() {
    todos = todos.add(Todo { id: todos.length(), text: draft, done: false })
    draft = ""
}

<code>page</code> Home <code>at</code> "/"
  <code>input</code> "What needs doing?" <code>bind</code> draft <code>do</code> add()
  <code>if</code> todos.length() == 0
    <code>text</code> "Nothing yet."
  <code>else</code>
    <code>each</code> todo, i <code>in</code> todos <code>by</code> todo.id
      <code>check</code> "{todo.text}" <code>bind</code> todos[i].done</pre>
  <p>An action is the only place state may change, so you always know where to look. After by, name something unique to each item, and rows keep their place when the list is reordered. When a row does change place, it glides there.</p>
  <p>Lists answer questions in one line. Give a list method a rule for one item, written as <code>item => ...</code>:</p>
  <pre><code>derive</code> open = todos.filter(t => !t.done)
<code>derive</code> left = todos.count(t => !t.done)
<code>derive</code> byName = todos.sortBy(t => t.text.lower())
<code>derive</code> total = orders.sum(o => o.price)
<code>derive</code> names = people.map(p => p.name).join(", ")</pre>
  <p>The methods are filter, map, sortBy, any, all, count and sum, with reversed() and take(n) beside them. Put a minus in front of a number to sort from high to low: <code>sortBy(p => -p.likes)</code>.</p>

  <h2>7. Components: name a piece once, use it everywhere</h2>
  <pre><code>component</code> PostCard(p: Post)
  <code>card</code>
    <code>row</code> top
      <code>avatar</code> "{p.author}"
      <code>column</code> tight
        <code>text</code> "{p.author}" strong
        <code>text</code> "{p.text}"
        <code>slot</code>

<code>page</code> Home <code>at</code> "/"
  <code>each</code> p <code>in</code> posts <code>by</code> p.id
    PostCard(p)
      <code>button</code> "Like" quiet <code>do</code> like(p.id)</pre>
  <p>A component starts with a capital letter and says what it needs. Whatever you indent under it where you use it lands in its slot. The compiler writes each use out in full, so a component costs nothing when the app runs.</p>

  <h2>8. Saved state and live data</h2>
  <pre><code>saved state</code> name = "You"

<code>load</code> posts: [Post] <code>from</code> "https://example.com/posts?by={name.encoded()}"

<code>page</code> Home <code>at</code> "/"
  <code>if</code> posts.loading
    <code>text</code> "Loading..."
  <code>else if</code> posts.failed
    <code>text</code> "{posts.error}"
  <code>else</code>
    <code>each</code> p <code>in</code> posts.value <code>by</code> p.id
      <code>text</code> "{p.text}"</pre>
  <p>A saved state is kept on the device and is there on the next visit. A load fetches data from a server, checks that it has the shape you declared, and loads again whenever its address changes. In this playground the preview starts fresh each time; a built app keeps what it saves.</p>

  <h2>9. Send data, and say who is asking</h2>
  <pre><code>server</code> "https://api.example.com"
  <code>header</code> "Authorization" "Bearer {token}"

<code>action</code> share() {
    <code>send</code> NewPost { text: draft } <code>to</code> "https://api.example.com/posts" <code>then</code> shared <code>else</code> failed
}

<code>action</code> shared(saved: Post) {
    posts.value = posts.value.add(saved)
    draft = ""
}

<code>action</code> failed(reason: String) {
    problem = reason
}</pre>
  <p>An action can send a value to a server. When the answer arrives it is checked against the type the next action expects, and that action runs with it. If anything goes wrong, the other action runs with the reason in plain words. A server block names the headers every request to that server carries, so signing in is one send that stores a token. Add <code>as "PATCH"</code> or <code>as "DELETE"</code> to change or remove, and <code>secret</code> to an input for a password.</p>
  <p>While you build, <code>bld dev</code> gives every app a small data server under <code>/data/</code>, and this playground stands in for it. Pick the shared wall example to see an app read and write with no setup.</p>

  <h2>10. Shape it like an app</h2>
  <pre><code>app</code> "Studio"
  <code>layout</code> sidebar

<code>state</code> adding = false
<code>state</code> tab = "All"

<code>page</code> Home <code>at</code> "/" <code>icon</code> "home"
  <code>button</code> "New contact" <code>icon</code> "plus" <code>do</code> adding = true
  <code>tabs</code> "Show" <code>bind</code> tab
    <code>option</code> "All"
    <code>option</code> "Starred"
  <code>table</code> "Name" "Email" ""
    <code>each</code> c <code>in</code> contacts <code>by</code> c.id
      <code>line</code> "{c.name}" "{c.email}"
        <code>button</code> "Remove" <code>round quiet icon</code> "trash" <code>do</code> remove(c.id)

<code>dialog</code> "New contact" <code>bind</code> adding
  <code>input</code> "Name" <code>bind</code> name
  <code>button</code> "Add" <code>do</code> add()</pre>
  <p><code>layout sidebar</code> moves the pages into a bar down the side, and on a phone into a bar along the bottom. Each page can carry an icon. A dialog written outside the pages can be opened from any of them: set its state to true to open it, and it sets the state back to false when it is closed, by its close button, the Escape key or a click outside. Pick the studio dashboard example to see all of it working.</p>

  <h2>11. A page for one thing</h2>
  <pre><code>page</code> Post(id: String) <code>at</code> "/post/{id}"
  <code>button</code> "Back" <code>plain goto</code> back
  <code>each</code> p <code>in</code> posts.filter(p => p.id == id) <code>by</code> p.id
    <code>card as</code> "post-{p.id}"
      <code>text</code> "{p.text}"

<code>page</code> Home <code>at</code> "/"
  <code>each</code> p <code>in</code> posts <code>by</code> p.id
    <code>card goto</code> Post(p.id) <code>as</code> "post-{p.id}"
      <code>text</code> "{p.text}"</pre>
  <p>A page can take values from its address, so every post, person or order has a link of its own to share. <code>goto Post(p.id)</code> writes that address for you, and the compiler checks the value is there and of the right type. Give the same name to a thing on two pages with <code>as</code>, and it moves from its place on one to its place on the other.</p>

  <h2>12. Split an app into files</h2>
  <pre><code>import</code> "cards.bold"
<code>import</code> "pages/settings.bold"</pre>
  <p>Each file can hold pages, components, state, actions, anything but another app line. Mistakes are reported in the file they are in.</p>

  <h2>13. Accounts and shared data</h2>
  <pre><code>base</code> "dev"

<code>struct</code> Post { id: String, owner: String, created: Int, text: String }

<code>collection</code> posts <code>of</code> Post
  <code>read</code> everyone
  <code>write</code> members

<code>shared</code> feed <code>from</code> posts <code>take</code> 30

<code>action</code> share() {
    <code>add</code> Post { text: draft } <code>to</code> posts
    draft = ""
}

<code>page</code> Home <code>at</code> "/"
  <code>if</code> account.signedIn
    <code>input</code> "What is new?" <code>bind</code> draft <code>do</code> share()
  <code>else</code>
    SignIn()
  <code>each</code> p <code>in</code> feed.value <code>by</code> p.id
    <code>text</code> "{p.text}"</pre>
  <p>That is a whole app with accounts and a feed everyone shares. It runs on BOLD Base, from BOLD Studios. <code>collection</code> says what is kept and who may read and add. BOLD Base fills in <code>id</code>, <code>owner</code> and <code>created</code> itself, so nobody can post as somebody else, and only the owner can change or remove an item. <code>shared</code> is always up to date: what you add shows at once, is taken back if the server refuses it, and reaches everyone else within seconds.</p>
  <p>Here, and in <code>bld dev</code>, <code>base "dev"</code> uses a stand-in on your own computer. Press "Two people" above the preview to see both sides. To publish, make a database at boldstudios.io/base, put its publishable key in place of dev, and run <code>bld base push app.bold</code> once.</p>

  <h2>14. Menus, messages, keys and time</h2>
  <pre><code>action</code> drop(p: Post) {
    <code>remove</code> p <code>from</code> posts
    <code>toast</code> "Post deleted" "Undo" <code>do</code> restore(p)
}

<code>state</code> clock = now()
<code>every</code> 1 minute <code>do</code> clock = now()
<code>key</code> "n" <code>do</code> writing = true

<code>menu</code> "Your post" <code>round plain icon</code> "more"
  <code>button</code> "Delete" <code>icon</code> "trash" <code>do</code> drop(p)
<code>text</code> "{ago(p.created, clock)}" <code>small</code></pre>
  <p>A toast is a short message that goes away by itself, with a way back if you give it one. <code>every</code> runs while the page is looked at. <code>key</code> takes a key, or <code>"mod+k"</code> for Command or Control.</p>

  <h2>15. Make the look yours</h2>
  <pre><code>app</code> "My App"
  <code>theme</code> midnight <code>and</code> light
    accent "#8b7cff"
    radius 16
    font "Georgia"</pre>
  <p>Start from a theme and change what you like: background, panel, text, muted, accent, radius and font. The compiler measures the contrast of the colors you pick and stops you if the result would be hard to read. Two themes, one dark and one light, follow the device. Add <code>tabs "Look" bind look</code> with the options Auto, Light and Dark to let people choose.</p>

  <h2>16. Comments and craft</h2>
  <pre>// Anything after two slashes is a note to your future self.
// Write them generously. Clarity is kindness.</pre>

  <h2>17. Build it</h2>
  <pre>bld dev app.bold     // live preview that reloads on every save
bld check app.bold   // confirm it compiles clean
bld build app.bold   // outputs dist/index.html, ready to deploy</pre>
  <p>One finished page comes out, however many files went in. Put it on any web host and you are live.</p>

  <h2>The BOLD standard</h2>
  <p>Every app compiled by bld ships with responsive layout, SEO metadata, smooth page transitions, and the BOLD Studios footer credit. The design excellence is not optional and not extra work. It is the floor.</p>
</div>

<div class="foot">Designed and Developed by <a href="https://BOLDStudios.io">BOLD Studios</a>. &nbsp;BOLD and the bld toolchain are in-house technology of BOLD Ventures.</div>

<script>
(async function(){
  "use strict";
  // The BOLD compiler: the same Rust code as bld, as WebAssembly.
  ${loader}
  ${live}
  var EXAMPLES = ${inline(EXAMPLES)};
  var $ = function(id){ return document.getElementById(id); };
  var src = $("src"), status = $("status"), problems = $("problems"), pick = $("pick");
  var esc = function(s){ return s.replace(/&/g, "&amp;").replace(/</g, "&lt;"); };

  var packed = Uint8Array.from(atob("${wasm}"), function(c){ return c.charCodeAt(0); });
  var bytes = await new Response(new Blob([packed]).stream().pipeThrough(new DecompressionStream("gzip"))).arrayBuffer();
  var compile = load(bytes), call = function(q){ return compile.call(q); };
  var colors = boldColors(call({ op: "words" })), live = BoldLive(call);
  var one = live.view($("out"), "one"), two = live.view($("out2"), "two");

  // What is being written, and what the app has stored so far.
  var files = {}, file = "app.bold", world = BoldLive.world(), last = null;
  function open(name){
    var e = EXAMPLES[name];
    files = Object.assign({}, e.files);
    world = BoldLive.world(e.sample ? { base: call({ op: "sample", store: e.sample, now: Date.now() }) } : null);
    last = null;
    turn("app.bold");
    build();
  }
  function turn(f){
    file = f;
    src.value = files[f];
    $("edit").scrollTop = $("edit").scrollLeft = 0;
    paint();
  }
  function paint(){
    var bad = {}, names = Object.keys(files), errors = last && last.errors || [];
    errors.forEach(function(e){ if (e.file === file) bad[e.line] = 1; });
    $("paint").innerHTML = colors(src.value).map(function(l, i){ return bad[i + 1] ? '<span class="bad">' + l + "</span>" : l; }).join("\\n") + "\\n";
    src.style.width = $("paint").offsetWidth + "px";
    $("files").hidden = names.length < 2;
    $("files").innerHTML = names.map(function(f){ return '<button role="tab" aria-selected="' + (f === file) + '"' + (errors.some(function(e){ return e.file === f; }) ? ' class="bad"' : "") + ">" + esc(f) + "</button>"; }).join("");
  }
  $("files").addEventListener("click", function(e){ if (e.target.tagName === "BUTTON") turn(e.target.textContent); });
  function goTo(e){
    if (e.file !== file) turn(e.file);
    var lines = src.value.split("\\n"), start = lines.slice(0, e.line - 1).join("\\n").length + (e.line > 1 ? 1 : 0);
    src.focus();
    src.setSelectionRange(start, start + (lines[e.line - 1] || "").length);
    $("edit").scrollTop = Math.max(0, e.line * 23.4 - $("edit").clientHeight / 2);
  }

  var t = null;
  function build(){
    var t0 = performance.now(), r;
    try { r = call({ op: "build", main: "app.bold", files: files }); }
    catch (e) { compile = load(bytes); r = { ok: false, kind: "app", errors: [{ file: file, line: 1, message: "the compiler stopped unexpectedly: " + e.message }] }; }
    var took = (performance.now() - t0).toFixed(1) + " ms";
    last = r;
    problems.hidden = r.ok;
    problems.textContent = "";
    paint();
    $("two").disabled = r.kind !== "app";
    if (r.kind === "program" && (r.ok || r.output)) one.print(r.output);
    if (r.ok) {
      if (r.kind === "app") show(r);
      status.innerHTML = '<span class="ok">&#10003;</span> ' + (r.kind === "app" ? "built in " : "ran in ") + took;
      return;
    }
    status.innerHTML = '<span class="err">&#10007;</span> ' + r.errors.length + (r.errors.length === 1 ? " problem" : " problems");
    r.errors.forEach(function(e){
      var b = document.createElement("button");
      b.type = "button";
      b.innerHTML = "<b>" + (Object.keys(files).length > 1 ? esc(e.file) + ", " : "") + "line " + e.line + "</b>  " + esc(e.message);
      b.onclick = function(){ goTo(e); };
      problems.append(b);
    });
  }
  function show(r){
    var source = { main: "app.bold", files: Object.assign({}, files) };
    [one, two].forEach(function(v){ if (!v.frame.hidden) v.show(r.html, source, world); });
  }
  $("two").addEventListener("click", function(){
    $("out2").hidden = !$("out2").hidden;
    this.setAttribute("aria-pressed", String(!$("out2").hidden));
    if (last && last.ok && last.kind === "app" && !$("out2").hidden) two.show(last.html, { main: "app.bold", files: Object.assign({}, files) }, world);
  });
  function soon(){ files[file] = src.value; paint(); clearTimeout(t); t = setTimeout(build, 200); }
  src.addEventListener("input", soon);
  Object.keys(EXAMPLES).forEach(function(name){ pick.add(new Option(name)); });
  pick.addEventListener("change", function(){ open(pick.value); });
  src.addEventListener("keydown", function(e){
    // Tab indents. Escape first lets Tab leave the editor.
    if (e.key === "Escape") { src.dataset.leave = "1"; return; }
    if (e.key === "Tab" && !e.shiftKey && !src.dataset.leave) {
      e.preventDefault();
      if (!document.execCommand("insertText", false, "  ")) { src.setRangeText("  ", src.selectionStart, src.selectionEnd, "end"); soon(); }
    }
    delete src.dataset.leave;
  });
  open(pick.value);

  // tabs
  var playView = document.getElementById("playView");
  var learnView = document.getElementById("learnView");
  document.querySelectorAll(".tab").forEach(function(tab){
    tab.onclick = function(){
      document.querySelectorAll(".tab").forEach(function(x){ x.classList.remove("on"); });
      tab.classList.add("on");
      var learn = tab.getAttribute("data-view") === "learn";
      playView.classList.toggle("off", learn);
      learnView.classList.toggle("on", learn);
    };
  });
})();
</script>
</body>
</html>`;

fs.writeFileSync(__dirname + "/../bold-playground.html", html);
console.log("playground built: " + (html.length / 1024).toFixed(1) + " KB");
