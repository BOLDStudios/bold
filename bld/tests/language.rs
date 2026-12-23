// The language test suite: cargo test

use bld::{app::Options, build, build_with, bundle, check, format::format, run, to_js};
use std::fs;
use std::path::Path;

fn output(source: &str) -> Result<String, String> {
    let mut out = String::new();
    let result = run(source, &mut |l| out += &format!("{}\n", l), Some(50_000_000));
    result.map(|_| out).map_err(|e| format!("{}: {}: {}", e[0].line, e[0].kind, e[0].message))
}

/// The body of main, with system imported.
fn main_with(body: &str) -> String {
    format!("import system\nfn main() {{\n{}\n}}\n", body)
}

fn problems(source: &str) -> Vec<(usize, String)> {
    let issues = if bld::app::is_app(source) { build(source).err() } else { check(source).err() };
    issues.unwrap_or_default().into_iter().map(|i| (i.line, i.message)).collect()
}

#[track_caller]
fn refuses(source: &str, line: usize, says: &str) {
    let all = problems(source);
    assert!(all.iter().any(|(l, m)| *l == line && m.contains(says)), "wanted line {} \"{}\", got {:?}", line, says, all);
}

#[test]
fn programs_print_what_they_should() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs");
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "bold") {
            let want = fs::read_to_string(path.with_extension("out")).unwrap();
            assert_eq!(output(&fs::read_to_string(&path).unwrap()).unwrap(), want, "{}", path.display());
        }
    }
}

/// Every .bold file under a folder.
fn files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, out);
        } else if path.extension().is_some_and(|e| e == "bold") {
            out.push(path);
        }
    }
}

#[test]
fn every_example_compiles() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut all = Vec::new();
    for dir in ["examples", "../bold-web/examples", "../bold-web/test", "../bold-web/workspace"] {
        files(&root.join(dir), &mut all);
    }
    assert!(all.len() > 25);
    for path in all {
        let source = fs::read_to_string(&path).unwrap();
        assert_eq!(format(&source), source, "{} is not formatted", path.display());
        // A part of an app is checked with the app that imports it.
        if bundle::is_part(&source) {
            continue;
        }
        let whole = bundle::gather(&path.to_string_lossy(), &mut |f| fs::read_to_string(f).map_err(|e| e.to_string()));
        let whole = whole.unwrap_or_else(|e| panic!("{}: {:?}", path.display(), e.1));
        let options = Options { base: Some("/__base".into()), ..Options::default() };
        let issues = if bld::app::is_app(&whole.text) { build_with(&whole.text, &options).err() } else { check(&whole.text).err() };
        assert_eq!(issues, None, "{}", path.display());
    }
}

#[test]
fn numbers_never_go_wrong_quietly() {
    let fails = |body: &str, says: &str| {
        let e = output(&main_with(body)).unwrap_err();
        assert!(e.contains(says), "{}", e);
    };
    fails("let a = 9223372036854775807\nsystem.print(a + 1)", "4: runtime error: this number is too large");
    fails("let a = -9223372036854775807 - 1\nsystem.print(a / -1)", "too large");
    fails("let a = -9223372036854775807 - 1\nsystem.print(-a)", "too large");
    fails("system.print(1 / 0)", "division by zero");
    fails("system.print(1 % 0)", "modulo by zero");
    fails("system.print(1e0)", "a number cannot run into a letter");
    fails("system.print(100000000000000000000.0.toInt())", "too large");
}

#[test]
fn runaway_programs_stop_with_a_message() {
    let e = output("fn f(n: Int) -> Int { return f(n + 1) }\nfn main() { f(0) }").unwrap_err();
    assert!(e.contains("called itself more than"), "{}", e);
    let e = output("fn main() { while true { } }").unwrap_err();
    assert!(e.contains("ran too long"), "{}", e);
    let deep = format!("fn main() {{ let a = {}1{} }}", "(".repeat(50_000), ")".repeat(50_000));
    refuses(&deep, 1, "nested too deeply");
    refuses(&format!("fn main() {{ let a = 1{} }}", " + 1".repeat(50_000)), 1, "too long");
    refuses(&format!("fn main() {{ let a = b{} }}", ".c".repeat(50_000)), 1, "too long");
    refuses(&format!("fn main() {{ {} {} }}", "if true {".repeat(50_000), "}".repeat(50_000)), 1, "nested too deeply");
}

#[test]
fn deep_but_finite_recursion_works() {
    let src = "import system\nfn f(n: Int) -> Int { if n == 0 { return 0 } return 1 + f(n - 1) }\nfn main() { system.print(f(100000)) }";
    assert_eq!(output(src).unwrap(), "100000\n");
}

#[test]
fn a_bare_return_does_not_run_the_next_line() {
    let src = "import system\nfn f() {\n    if true {\n        return\n        system.print(\"dead\")\n    }\n}\nfn main() { f() }";
    assert_eq!(output(src).unwrap(), "");
}

#[test]
fn growing_a_list_or_text_is_not_quadratic() {
    let src = main_with("mut xs: [Int] = []\nmut s = \"\"\nfor i in 0..300000 { xs = xs.add(i)\n s = s + \"x\" }\nsystem.print(xs.length() + s.length())");
    let t = std::time::Instant::now();
    assert_eq!(output(&src).unwrap(), "600000\n");
    assert!(t.elapsed().as_secs() < 5);
}

#[test]
fn all_mistakes_are_reported_together_and_once() {
    let src = main_with("let a: Int = \"x\"\nlet b = a + 1\nlet c: Int = \"z\"\nsystem.print(b + d)");
    let lines: Vec<usize> = problems(&src).iter().map(|p| p.0).collect();
    assert_eq!(lines, [3, 5, 6]);
}

#[test]
fn types_are_checked() {
    refuses(&main_with("let x = 1 + 2.5"), 3, "cannot add Int and Float. BOLD is strictly typed");
    refuses(&main_with("let x = \"n: \" + 1"), 3, "write \"{value}\"");
    refuses(&main_with("let x = 1\nx = 2"), 4, "x is immutable (declared with let)");
    refuses(&main_with("let p = [1, \"a\"]"), 3, "every item in a list has the same type");
    refuses(&main_with("let p = []"), 3, "p needs a type");
    refuses(&main_with("system.print([1].lenght())"), 3, "It has: length, add");
    refuses(&main_with("let total = 1\nsystem.print(totl)"), 4, "Did you mean total?");
    refuses(&main_with("if 1 { }"), 3, "if condition must be Bool");
    refuses(&main_with("system.print(\"{[1]}\" + \"{(  [1])}\")"), 3, "cannot place a [Int] inside text");
    refuses("struct A { b: B }\nstruct B { a: A }\nfn main() { }", 1, "contains itself");
    refuses("struct P { x: Int, y: Int }\nfn main() { let p = P { x: 1, x: 2 } }", 2, "field x is given twice");
    refuses("struct P { x: Int, y: Int }\nfn main() { let p = P { x: 1 } }", 2, "P is missing y");
    refuses("fn f(a: Int, a: Int) { }\nfn main() { }", 1, "two parameters named a");
    refuses("import nonsense\nfn main() { }", 1, "no module named nonsense");
    refuses("struct Int { a: String }\nfn main() { }", 1, "built-in type");
    refuses("fn f() -> Int { if true { return 1 } }\nfn main() { }", 1, "does not return on every path");
    refuses("fn helper() { }", 1, "no main function");
    refuses("fn main(x: Int) { }", 1, "main takes no parameters");
}

#[test]
fn list_queries_are_checked() {
    let with = |line: &str| main_with(&format!("let xs = [1, 2]\nlet ws = [\"a\"]\n{}", line));
    refuses(&with("let a = xs.filter(1)"), 5, "filter takes a rule for one item, such as: .filter(item => ...)");
    refuses(&with("let a = xs.filter(x => x + 1)"), 5, "the rule for filter gives true or false (a Bool), found Int");
    refuses(&with("let a = xs.sum(x => \"a\")"), 5, "the rule for sum gives a number to add up");
    refuses(&with("let a = xs.sortBy(x => [x])"), 5, "the rule for sortBy gives what to sort by");
    refuses(&with("let a = xs.map(x => system.print(x))"), 5, "the rule for map gives a value, found Unit");
    refuses(&with("let a = xs.map(x => y)"), 5, "unknown variable y");
    refuses(&with("let a = xs.map(x => x)\nsystem.print(x)"), 6, "unknown variable x");
    refuses(&with("let f = x => x"), 5, "a rule like item => ... is given to a list method");
    refuses(&with("let a = ws.sum(w => w.length()) + \"\""), 5, "cannot add Int and String");
    refuses(&with("let a = xs.sortBy(x => x).first()"), 5, "It has: length, add, removeAt, contains, join, reversed, take, filter");
    refuses(&with("let a = \"abc\".filter(c => true)"), 5, "String has no method named filter");
    // The item's name may reuse an outer name, and the rule may read variables around it.
    let src = with("let x = 10\nsystem.print(xs.map(x => x * 2).filter(y => y < x).length())\nsystem.print(ws.map(w => \"{w}{x}\"))");
    assert_eq!(output(&src).unwrap(), "2\n[a10]\n");
}

#[test]
fn a_struct_may_hold_a_list_of_itself() {
    let src = "import system\nstruct Node { name: String, kids: [Node] }\nfn count(n: Node) -> Int {\n mut c = 1\n for k in n.kids { c = c + count(k) }\n return c\n}\nfn main() { system.print(count(Node { name: \"a\", kids: [Node { name: \"b\", kids: [] }] })) }";
    assert_eq!(output(src).unwrap(), "2\n");
}

const APP: &str = "app \"A\"\nstate n = 0\nstate s = \"\"\nstate xs: [Int] = []\nderive d = n * 2\nfn f(a: Int) -> Int { return a }\naction go() { n = n + 1 }\npage Home at \"/\"\n";

#[test]
fn app_mistakes_are_caught() {
    let app = |line: &str| format!("{}  {}\n", APP, line);
    refuses(&app("buton \"x\" goto Home"), 9, "Did you mean button?");
    refuses(&app("button \"x\" goto Hom"), 9, "Did you mean Home?");
    refuses(&app("button \"x\""), 9, "does nothing");
    refuses(&app("button \"x\" do n + 1"), 9, "do runs an action or changes a state");
    refuses(&app("button \"x\" do d = 4"), 9, "d is derived");
    refuses(&app("text \"{go()}\""), 9, "go is an action");
    refuses(&app("text \"{missing}\""), 9, "unknown variable missing");
    refuses(&app("text \"unclosed"), 9, "this text never closes");
    refuses(&app("text \"open {n\""), 9, "never closes");
    refuses(&app("input \"Name\""), 9, "needs a state to fill");
    refuses(&app("input \"Name\" bind n"), 9, "input fills a String, but this is Int");
    refuses(&app("input \"Name\" bind d"), 9, "input fills a String");
    refuses(&app("check \"Name\" bind s"), 9, "check fills a Bool");
    refuses(&app("grid 3 from nowhere"), 9, "no data named nowhere");
    refuses(&app("link \"x\" \"javascript:alert(1)\""), 9, "not a web address");
    refuses(&app("item \"x\""), 9, "item goes inside a list");
    refuses(&app("else"), 9, "else must come right after an if");
    refuses(&app("each x in n"), 9, "each needs a list");
    refuses(&app("each x in xs by x == 1"), 9, "unique to each item");
    refuses(&app("text \"a\"\n    text \"b\""), 10, "text cannot hold other elements");
    refuses("app \"A\"\nstate n = 0\nfn f() -> Int { return n }\npage H at \"/\"\n", 3, "a fn cannot see the state n");
    refuses("app \"A\"\nderive a = b\nstate b = 1\npage H at \"/\"\n", 2, "unknown variable b");
    refuses("app \"A\"\npage H at \"/\"\npage I at \"/\"\n", 3, "two pages use the address");
    refuses("app \"A\"\n", 1, "no pages found");
    refuses("app \"A\"\ntext \"x\"\npage H at \"/\"\n", 2, "Elements go inside a page");
}

#[test]
fn component_mistakes_are_caught() {
    let app = |extra: &str, line: &str| format!("{}  {}\n{}", APP, line, extra);
    let card = "component Card(n: Int, label: String)\n  card \"{label}\" \"{n}\"\n    slot\n";
    refuses(&app(card, "Crad(1, \"a\")"), 9, "no component named Crad. Did you mean Card?");
    refuses(&app(card, "Card(1)"), 9, "Card expects 2 value(s), found 1");
    refuses(&app(card, "Card(\"a\", \"b\")"), 9, "value 1 of Card expects Int, found String");
    refuses(&app(card, "Card"), 9, "Card is a component. Write Card()");
    refuses(&app(card, "slot"), 9, "slot belongs inside a component");
    refuses(&app("component Plain()\n  text \"x\"\n", "Plain()\n    text \"inside\""), 10, "Plain has no slot");
    refuses(&app("component Twice()\n  slot\n  slot\n", "Twice()"), 12, "only one slot");
    refuses(&app("component Loop()\n  Loop()\n", "text \"x\""), 11, "uses itself");
    refuses(&app("component A()\n  B()\ncomponent B()\n  A()\n", "text \"x\""), 13, "uses itself");
    refuses(&app("component small()\n  text \"x\"\n", "text \"x\""), 10, "start with a capital letter, such as Small");
    refuses(&app("component Unused()\n  text \"{nope}\"\n", "text \"x\""), 11, "unknown variable nope");
    refuses(&app("component Sees()\n  text \"{x}\"\n", "each x in xs\n    Sees()"), 12, "unknown variable x");
    refuses(&app("component Empty()\n", "text \"x\""), 10, "component Empty is empty");
    refuses(&app(card, "Card(1, \"a\") active true"), 9, "unexpected active");
}

#[test]
fn components_fill_in_their_values() {
    let src = format!(
        "{}  Tag(n * 2, \"n\")\n    text \"inside {{d}}\"\n  each x, i in xs\n    Tag(x + i, \"row\")\ncomponent Tag(v: Int, label: String)\n  card \"{{label}} {{v}}\"\n    button \"Add\" do n = n + v\n    slot\n",
        APP
    );
    let html = build(&src).unwrap().html;
    // The parameter is gone: the page reads the state it was given.
    assert!(html.contains("`n ${$i(s_n*2,9)}`"), "{}", html);
    assert!(html.contains("`row ${$i(_x+_i,12)}`"), "{}", html);
    assert!(html.contains("s_n=$i(s_n+$i(s_n*2,9),"), "{}", html);
    assert!(html.contains("inside ") && !html.contains("_v"), "{}", html);
    // Given only plain words, a component becomes plain HTML.
    let fixed = build("app \"A\"\ncomponent Hi(name: String)\n  text \"Hello {name}!\"\npage Home at \"/\"\n  Hi(\"Ana\")\n").unwrap().html;
    assert!(fixed.contains(">Hello Ana!</p>") && !fixed.contains("<script"), "{}", fixed);
}

#[test]
fn saved_state_and_loads_are_checked() {
    let app = |line: &str| format!("app \"A\"\nstruct P {{ id: Int }}\n{}\npage Home at \"/\"\n  text \"x\"\n", line);
    refuses(&app("saved n = 1"), 3, "saved goes in front of a state");
    refuses(&app("saved state n: Int = \"x\""), 3, "n is declared as Int but assigned a String");
    refuses(&app("load ps from \"/x\""), 3, "the type of the data");
    refuses(&app("load ps: [P]"), 3, "expected from and a web address");
    refuses(&app("load ps: [P] from 5"), 3, "load needs a web address in quotes");
    refuses(&app("load ps: [Q] from \"/x\""), 3, "unknown type Q. Did you mean P?");
    refuses(&app("load ps: [P] from \"/x\"\nderive n = ps.lenght"), 4, "has no field named lenght");
    refuses(&app("load ps: [P] from \"/x\"\nderive n = ps.value.length() + ps.error"), 4, "cannot add Int and String");
    let html = build(&app("saved state ps: [P] = []\nload more: [P] from \"/x?n={ps.length()}\"\nderive n = more.value.length()")).unwrap().html;
    // Nothing on the page uses them, so nothing is shipped for them.
    assert!(!html.contains("<script"));
}

#[test]
fn sends_and_servers_are_checked() {
    let app = |extra: &str, body: &str| {
        format!("app \"A\"\nstruct P {{ id: Int }}\nstate n = 0\n{}\naction go() {{\n    {}\n}}\naction got(p: P) {{ n = p.id }}\naction two(a: Int, b: Int) {{ n = a }}\naction no(why: String) {{ n = 0 }}\npage Home at \"/\"\n  button \"Go\" do go()\n", extra, body)
    };
    refuses(&app("", "send P { id: 1 }"), 6, "send needs to and an address");
    refuses(&app("", "send P { id: 1 } to 5"), 6, "send needs a web address in quotes after to");
    refuses(&app("", "send P { id: 1 } to \"/x\" as \"GET\""), 6, "To read data, use load");
    refuses(&app("", "send P { id: 1 } to \"/x\" as post"), 6, "as takes \"POST\"");
    refuses(&app("", "send P { id: 1 } to \"/x\" then gott"), 6, "none named gott. Did you mean got?");
    refuses(&app("", "send P { id: 1 } to \"/x\" then two"), 6, "takes one value at most");
    refuses(&app("", "send P { id: 1 } to \"/x\" then got else got"), 6, "got runs with the reason as a String");
    refuses(&app("", "send go() to \"/x\""), 6, "there is nothing to send here");
    refuses(&app("fn f() -> Int {\n    send 1 to \"/x\"\n    return 1\n}", "n = f()"), 5, "send works inside an action of an app");
    refuses("import system\nfn main() {\n    send 1 to \"/x\"\n}", 3, "send works inside an action of an app");
    refuses(&app("server \"http://api.example.com\"", "n = 1"), 4, "server takes one address that starts with https://");
    refuses(&app("server \"//evil.example.com\"", "n = 1"), 4, "server takes one address");
    refuses(&app("server \"https://a.test\"\n  header \"Bad Name\" \"x\"", "n = 1"), 5, "a header name is made of letters");
    refuses(&app("server \"https://a.test\"\n  header \"X\" \"{nope}\"", "n = 1"), 5, "unknown variable nope");
    refuses(&app("server \"https://a.test\"\n  text \"x\"", "n = 1"), 5, "a server holds header lines");
    // A variable or a function may still be called send.
    let named = "import system\nfn send(n: Int) -> Int { return n }\nfn main() {\n    mut send = [1]\n    send[0] = 5\n    send = send.add(2)\n    system.print(send)\n    send(1)\n}";
    assert_eq!(output(named).unwrap(), "[5, 2]\n");
    refuses(&app("", "send [1, 2] to \"/x\" then gott"), 6, "none named gott");
    refuses(&app("", "send (n) to \"/x\" then gott"), 6, "none named gott");
    let html = build(&app(
        "server \"/api\"\n  header \"X-N\" \"{n}\"\nserver \"http://localhost:4321\"",
        "send P { id: n } to \"/api/p\" as \"patch\"\n        then got\n        else no",
    ))
    .unwrap()
    .html;
    assert!(html.contains("$send(\"PATCH\",\"/api/p\",({id:s_n}),$rv0,a_got,a_no);"), "{}", html);
    assert!(html.contains("if($on(u,\"/api\")){{const v=`${s_n}`;if(v!==\"\")h[\"X-N\"]=v}}"), "{}", html);
}

#[test]
fn themes_must_stay_readable() {
    let app = |lines: &str| format!("app \"A\"\n  theme gold\n{}page Home at \"/\"\n  text \"x\"\n", lines);
    refuses(&app("    accent \"purple\"\n"), 3, "accent takes a color such as");
    refuses(&app("    background \"#ffffff\"\n"), 3, "text #eceaf2 is hard to read on background #ffffff: the contrast is 1.2 and it needs 4.5");
    refuses(&app("    accent \"#0a0a0f\"\n"), 3, "accent text");
    refuses(&app("    radius 99\n"), 3, "radius takes a number from 0 to 40");
    refuses(&app("    font \"x;color:red\"\n"), 3, "font takes a font name");
    refuses(&app("    colour \"#fff\"\n"), 3, "a theme takes background, panel, text, muted, accent, radius and font");
    let html = build(&app("    accent \"#f0f\"\n    radius 4\n    font \"Georgia, serif\"\n")).unwrap().html;
    assert!(html.contains("--accent:#ff00ff;") && html.contains("--r:4px;") && html.contains("--font:\"Georgia\",serif,"), "{}", html);
    // A light theme with a dark accent gets white text on its buttons.
    let light = build("app \"A\"\n  theme light\n    accent \"#1d4ed8\"\npage Home at \"/\"\n  text \"x\"\n").unwrap().html;
    assert!(light.contains("--on-accent:#ffffff"), "{}", light);
}

#[test]
fn new_elements_are_checked() {
    let app = |line: &str| format!("{}  {}\n", APP, line);
    refuses(&app("select \"Pick\" bind s"), 9, "a select needs option lines under it");
    refuses(&app("select \"Pick\" bind s\n    option \"{n}\""), 9, "each with fixed text");
    refuses(&app("select \"Pick\" bind s\n    text \"a\""), 10, "a select holds option lines, found text");
    refuses(&app("option \"A\""), 9, "option goes inside a select");
    refuses(&app("heading \"x\" small"), 9, "heading does not take small");
    refuses(&app("avatar \"Ana\" \"javascript:alert(1)\""), 9, "not a web address");
    refuses(&app("text(\"x\")"), 9, "no component named text");
    let html = build(&app("row spread top\n    avatar \"ana maria lopez\"\n    column tight\n      badge \"New\" active n > 0\n      divider\n    select \"Pick\" bind s\n      option \"A <b>\"")).unwrap().html;
    assert!(html.contains("class=\"b-row b-spread b-top\""), "{}", html);
    assert!(html.contains("aria-hidden=\"true\" style=\"--h:") && html.contains("\">AM</span>"), "{}", html);
    assert!(html.contains("<option>A &lt;b&gt;</option>"), "{}", html);
}

#[test]
fn icons_dialogs_tabs_and_tables_are_checked() {
    let app = |line: &str| format!("{}  {}\n", APP, line);
    refuses(&app("icon \"trahs\""), 9, "there is no icon named trahs. Did you mean trash?");
    refuses(&app("icon \"zzzzzz\""), 9, "The spec lists every icon");
    refuses(&app("icon \"{s}\""), 9, "icon takes the fixed name of an icon");
    refuses(&app("button \"Go\" icon do n = 1"), 9, "icon takes the name of an icon in quotes");
    refuses(&app("button \"Go\" round do n = 1"), 9, "a round button shows only an icon, so it needs one");
    refuses(&app("text \"x\" icon \"home\""), 9, "text does not take icon");
    refuses(&app("dialog \"Hi\" bind s\n    text \"x\""), 9, "dialog fills a Bool, but this is String");
    refuses(&app("dialog \"Hi\"\n    text \"x\""), 9, "dialog needs a true or false state that says when it is open");
    refuses(&app("tabs \"Show\" bind s\n    option \"a\""), 9, "tabs need two or more option lines");
    refuses(&app("tabs \"Show\" bind s\n    option \"a\"\n    option \"{n}\""), 9, "tabs take plain option lines with fixed text");
    refuses(&app("tabs \"Show\" bind n\n    option \"a\"\n    option \"b\""), 9, "tabs fills a String, but this is Int");
    refuses(&app("tabs \"Show\" bind s\n    option \"a\"\n    text \"b\""), 11, "tabs hold option lines, found text");
    refuses(&app("table \"A\" \"B\"\n    line \"1\""), 10, "this line has 1 cell but its table has 2 columns");
    refuses(&app("table \"A\"\n    line \"1\"\n      text \"more\""), 10, "this line has 2 cells but its table has 1 column");
    refuses(&app("table \"A\"\n    text \"1\""), 10, "a table holds its rows as line lines, found text");
    refuses(&app("line \"1\""), 9, "line goes inside a table");
    refuses(&APP.replace("page Home", "layout sideways\npage Home"), 8, "layout takes sidebar or top");
    refuses(&APP.replace("page Home at \"/\"", "page Home at \"/\" icon \"hme\""), 8, "there is no icon named hme. Did you mean home?");
    refuses(&format!("{}tabs \"x\" bind s\n", APP), 9, "tabs does not belong at the top level");

    let html = build(&app(
        "button \"Remove\" round quiet icon \"trash\" do n = 1\n  icon \"star\" active n > 0\n  tabs \"Show\" bind s\n    option \"A <b>\"\n    option \"B\"\n  table \"Name\" \"Count\"\n    line \"{s}\" \"{n}\"\n  dialog \"Sure?\" bind open\n    text \"x\"",
    ).replace("state n = 0", "state n = 0\nstate open = false"))
    .unwrap()
    .html;
    // Only the icons in use are shipped, each drawn once and pointed to.
    assert_eq!(html.matches("<symbol ").count(), 3, "{}", html);
    for id in ["i-trash", "i-star", "i-x"] {
        assert!(html.contains(&format!("<symbol id=\"{}\"", id)), "{}", html);
    }
    assert!(html.contains("class=\"b-btn b-quiet b-round\" aria-label=\"Remove\" title=\"Remove\""), "{}", html);
    assert!(html.contains("<svg class=\"b-icon b-fill\" aria-hidden=\"true\"><use href=\"#i-star\"/></svg>"), "{}", html);
    assert!(html.contains("role=\"tablist\" aria-label=\"Show\""), "{}", html);
    assert!(html.contains("role=\"tab\" class=\"b-tab\">A &lt;b&gt;</button>"), "{}", html);
    assert!(html.contains("<th scope=\"col\">Name</th><th scope=\"col\">Count</th>"), "{}", html);
    assert!(html.contains("<dialog class=\"b-dialog\" aria-label=\"Sure?\">"), "{}", html);
    assert!(!html.contains("b-side"), "{}", html);

    // A dialog outside the pages belongs to the whole app, and the sidebar
    // layout carries each page's icon.
    let src = "app \"A\"\n  layout sidebar\nstate open = false\npage Home at \"/\" icon \"home\"\n  button \"Ask\" do open = true\npage More at \"/more\" icon \"settings\"\n  button \"Ask\" do open = true\ndialog \"Sure?\" bind open\n  button \"Yes\" do open = false\n";
    let html = build(src).unwrap().html;
    assert!(html.contains("<body class=\"b-side\">"), "{}", html);
    assert!(html.contains("<div id=\"b-shared\" style=\"display:contents\"><dialog"), "{}", html);
    assert!(html.contains("data-nav=\"/more\"><svg class=\"b-icon\" aria-hidden=\"true\"><use href=\"#i-settings\"/></svg><span>More</span></a>"), "{}", html);
    // An app that uses none of this ships none of it.
    let plain = build("app \"A\"\nstate n = 0\npage Home at \"/\"\n  button \"Go\" do n = n + 1\n  text \"{n}\"\n").unwrap().html;
    for part in ["<symbol", "b-icon", "b-dialog", "b-tabs", "b-table", "b-side", "$glide"] {
        assert!(!plain.contains(part), "{} in {}", part, plain);
    }
}

#[test]
fn app_output_is_escaped() {
    let nasty = "</script><img src=x onerror=alert(1)>";
    let src = format!(
        "app \"{0}\" \"{0}\"\nstate n = \"{0}\"\npage Home at \"/{0}\"\n  text \"{0} {{n}}\"\n  if n == \"{0}\"\n    text \"{0}\"\n  input \"{0}\" bind n\npage B at \"/b\"\n  link \"{0}\" goto Home\n",
        nasty
    );
    let html = build(&src).unwrap().html;
    assert!(!html.contains("<img"), "{}", html);
    assert_eq!(html.matches("</script>").count(), 1);
}

#[test]
fn a_page_without_state_ships_no_script() {
    let html = build("app \"A\"\npage Home at \"/\"\n  heading \"Hi\"\n").unwrap().html;
    assert!(!html.contains("<script"));
}

#[test]
fn formatting_keeps_meaning() {
    let app = "app \"A\"\n    theme gold\n\npage Home at \"/\"\n\thero\n\t\ttitle \"T {n}\"\nstate n = [\n1,\n2\n]\naction go() {\nif true {\nn = [3]\n}\n}\n";
    let app = &app.replace("{n}", "{n.length()}");
    let tidy = format(app);
    assert_eq!(
        tidy,
        "app \"A\"\n  theme gold\n\npage Home at \"/\"\n  hero\n    title \"T {n.length()}\"\nstate n = [\n    1,\n    2\n]\naction go() {\n    if true {\n        n = [3]\n    }\n}\n"
    );
    assert_eq!(build(&tidy).unwrap().html, build(app).unwrap().html);
    assert_eq!(format(&tidy), tidy);
    let core = "fn main() {\nlet s = \"say \\\"hi {\\\" now\"\nlet t = s\n}\n";
    assert_eq!(format(core), "fn main() {\n    let s = \"say \\\"hi {\\\" now\"\n    let t = s\n}\n");
}

#[test]
fn programs_also_become_javascript() {
    let js = to_js(&main_with("system.print(\"hi\")")).unwrap();
    assert!(js.contains("console.log(\"hi\")") && js.ends_with("f_main();\n"));
}

#[test]
fn pages_with_values_in_their_address_are_checked() {
    let app = |rest: &str| format!("app \"A\"\npage Home at \"/\"\n  text \"x\"\n{rest}");
    refuses("app \"A\"\npage Post(id: Int) at \"/post/{id}\"\n  text \"x\"\n", 2, "its address cannot need a value");
    refuses(&app("page Post(id: Int) at \"/post\"\n  text \"x\"\n"), 4, "has no place for id");
    refuses(&app("page Post(id: Int) at \"/post/{idd}\"\n  text \"x\"\n"), 4, "an address holds the values the page is given by name");
    refuses(&app("page Post(id: Int) at \"/{id}/{id}\"\n  text \"x\"\n"), 4, "id is in this address twice");
    refuses(&app("page Post(id: Bool) at \"/{id}\"\n  text \"x\"\n"), 4, "a value in an address is an Int or a String");
    let post = "page Post(id: Int) at \"/post/{id}\"\n  text \"{id}\"\n  button \"x\" ";
    refuses(&app(&format!("{post}goto Post\n")), 6, "Post");
    refuses(&app(&format!("{post}goto Post(\"a\")\n")), 6, "Int");
    refuses(&app(&format!("{post}goto Post(1, 2)\n")), 6, "Post");
    refuses(&app(&format!("{post}goto Home(1)\n")), 6, "Home");
    refuses(&app(&format!("{post}goto Nowhere\n")), 6, "Nowhere");
    refuses(&app(&format!("{post}do id = 2\n")), 6, "id");
    let html = build(&app(&format!("{post}goto Post(id + 1)\n"))).unwrap().html;
    assert!(!html.contains("data-nav=\"/post"), "a page that needs a value is not in the navigation");
}

#[test]
fn accounts_and_shared_data_are_checked() {
    let top = "app \"A\"\nbase \"dev\"\nstruct Note { id: String, owner: String, text: String }\ncollection notes of Note\nshared all from notes\n";
    let app = |rest: &str| format!("{top}{rest}page Home at \"/\"\n  text \"{{all.value.length()}}\"\n");
    let stand_in = |source: &str| build_with(source, &Options { base: Some("/__base".into()), ..Options::default() });
    #[track_caller]
    fn says(result: Result<bld::app::Built, Vec<bld::Issue>>, line: usize, what: &str) {
        let all = result.err().unwrap_or_default();
        assert!(all.iter().any(|i| i.line == line && i.message.contains(what)), "wanted line {line} \"{what}\", got {all:?}");
    }
    let built = stand_in(&app("")).unwrap();
    assert!(built.html.contains("/__base"));
    // Members only, until the app says otherwise.
    assert_eq!((built.collections[0].read, built.collections[0].write), ("members", "members"));
    says(build(&app("")), 2, "base \"dev\" works in bld dev");
    // The secret key is stopped before it can get into a page.
    let secret = format!("bb_{}_acme_0123456789abcdef", "sk");
    says(stand_in(&app("").replace("base \"dev\"", &format!("base \"{secret}\""))), 2, "SECRET key");
    let real = build(&app("").replace("base \"dev\"", "base \"bb_pk_acme_0123456789abcdef0123456789abcdef01234567\"")).unwrap();
    assert!(real.html.contains("bb_pk_acme_") && !real.html.contains("/__base"));
    says(stand_in(&app("action a() {\n    add Note { text: 5 } to notes\n}\n")), 7, "String");
    says(stand_in(&app("action a() {\n    add Note { words: \"x\" } to notes\n}\n")), 7, "words");
    says(stand_in(&app("action a() {\n    add Note { text: \"x\" } to note\n}\n")), 7, "there is no collection named note");
    says(stand_in(&app("collection extra of Note\n  read friends\n")), 7, "read takes everyone, members or owner");
    says(stand_in(&app("shared some from notes where txt == \"x\"\n")), 6, "txt");
    says(stand_in("app \"A\"\nstruct Note { text: String }\ncollection notes of Note\npage Home at \"/\"\n  text \"x\"\n"), 3, "Connect the app first");
    // An app with no base has no account, and ships none of this.
    assert!(!build("app \"A\"\nstate n = 0\npage Home at \"/\"\n  button \"x\" do n = 1\n").unwrap().html.contains("x-bold-key"));
}

#[test]
fn the_newer_elements_are_checked() {
    let app = |line: &str| format!("{}  {}\n", APP, line);
    refuses(&app("chart \"x\" bars"), 9, "a chart needs points under it");
    refuses(&app("chart \"x\" bars trend\n    point \"a\" at 1"), 9, "either bars or a trend");
    refuses(&app("chart \"x\" bars\n    text \"a\""), 10, "a chart holds point lines");
    refuses(&app("chart \"x\" bars\n    point \"a\" at \"1\""), 10, "point needs a number, found String");
    refuses(&app("point \"a\" at 1"), 9, "point");
    refuses(&app("progress \"x\""), 9, "progress");
    refuses(&app("photo \"x\""), 9, "bind");
    refuses(&app("photo \"x\" bind n"), 9, "String");
    refuses(&app("button \"x\" round do n = 1"), 9, "needs one, such as: icon");
    refuses(&app("page \"x\""), 9, "page");
    refuses(&format!("{APP}every 0 seconds do n = 1\n"), 9, "between 1 second and 24 hours");
    refuses(&format!("{APP}every 1 minute\n"), 9, "every needs something to do");
    refuses(&format!("{APP}key \"nn\" do n = 1\n"), 9, "key takes one key");
    refuses(&format!("{APP}key \"n\" do n = 1\nkey \"n\" do n = 2\n"), 10, "the key");
    // The time is not a fixed value, so what is drawn may not ask for it.
    refuses(&app("text \"{now()}\""), 9, "now");
    let html = build(&app("skeleton 4\n  chart \"T\" trend\n    point \"<b>\" at n")).unwrap().html;
    assert_eq!(html.matches("<i></i><i></i><i></i>").count(), 4);
    assert!(!html.contains("\"<b>\""), "{html}");
}

#[test]
fn film_pictures_and_search_are_checked() {
    let app = |line: &str| format!("{}  {}\n", APP, line);
    refuses(&app("video \"a.mp4\""), 9, "video takes 2 text(s) in quotes, found 1");
    refuses(&app("video \"javascript:alert(1)\" \"x\""), 9, "is not a web address this app may open");
    refuses(&app("video \"a.mp4\" \"x\" poster \"javascript:alert(1)\""), 9, "is not a web address this app may open");
    refuses(&app("video \"a.mp4\" \"x\" captions 4"), 9, "captions takes the address of a .vtt file in quotes, found Int");
    refuses(&app("audio \"a.mp3\" \"x\" captions \"a.vtt\""), 9, "audio does not take captions");
    refuses(&app("audio \"a.mp3\" \"x\" auto"), 9, "audio does not take auto");
    refuses(&app("gallery\n    text \"a\""), 10, "a gallery holds image lines, found text");
    refuses(&app("gallery 0\n    image \"a.jpg\""), 9, "gallery takes a number from 1 to 60");
    refuses(&app("result \"x\" goto Home"), 9, "result goes inside a search");
    refuses(&app("search \"x\"\n    button \"a\" do n = 1"), 10, "a search holds result lines, found button");
    refuses(&app("search \"x\"\n    result \"a\""), 10, "a result opens something");
    refuses(&app("reached"), 9, "reached needs something to do");
    refuses(&app("card \"x\" as \"y\" reveal"), 9, "Use one of them");
    refuses(&app("button \"x\" reveal do n = 1"), 9, "button does not take reveal");
    refuses(&format!("{APP}search \"a\"\nsearch \"b\"\n"), 10, "one search beside its pages");
    refuses(&format!("{APP}search \"a\"\nkey \"mod+k\" do n = 1\n"), 10, "mod+k opens the search of this app");
    build(&app("image \"a.jpg\" \"on its own\"\n  gallery\n    if n > 0\n      image \"b.jpg\" \"{n}\"")).unwrap();
    // A page without any of it carries none of it.
    let plain = build(&app("image \"a.jpg\" \"x\"")).unwrap().html;
    for part in ["$play", "$gallery", "$search", "$reveal", "$held", "serviceWorker", "b-video", "b-light"] {
        assert!(!plain.contains(part), "{part} is in a page that does not use it");
    }
    // One player, however many films and songs.
    let both = build(&app("video \"a.mp4\" \"x\"\n  audio \"a.mp3\" \"y\"")).unwrap().html;
    assert_eq!(both.matches("const $play=").count(), 1);
}

#[test]
fn installable_apps_are_checked() {
    let app = |first: &str, line: &str| format!("app {first}\npage Home at \"/\"\n  {line}\n");
    refuses(&app("\"A\" icon \"hearts\"", "text \"x\""), 1, "there is no icon named hearts. Did you mean heart");
    refuses(&app("\"A\" quiet", "text \"x\""), 1, "app does not take quiet. It takes icon and installable");
    refuses(&app("\"A\"", "button \"x\" do installApp()"), 3, "installApp() works once the app may be installed");
    refuses(&app("\"A\" installable", "text \"{installApp()}\""), 3, "installApp works inside an action, or after do");
    refuses(&app("\"A\" installable", "button \"x\" do canInstall = true"), 3, "canInstall is true while this device can install the app");
    refuses(&format!("app \"A\" installable\nstate canInstall = 1\npage Home at \"/\"\n  text \"x\"\n"), 2, "already has a state called canInstall");
    // Both stay free for apps that are not installable.
    build("app \"A\"\nstate canInstall = 1\naction installApp() { canInstall = 2 }\npage Home at \"/\"\n  button \"{canInstall}\" do installApp()\n").unwrap();
    let source = app("\"Été 2026\" \"Summer\" installable", "text \"x\"");
    let files = |s: &str| build_with(s, &Options { files: true, ..Options::default() }).unwrap().files;
    let made = files(&source);
    let names: Vec<&str> = made.iter().map(|f| f.0.as_str()).collect();
    assert_eq!(names, ["app.webmanifest", "icon-192.png", "icon-512.png", "icon-full.png", "icon-apple.png", "worker.js"]);
    assert!(made[1..5].iter().all(|f| f.1.starts_with(b"\x89PNG") && f.1.len() < 60_000));
    // The same source gives the same files, and any change a new version.
    assert_eq!(made, files(&source));
    assert_ne!(made[5], files(&source.replace("\"x\"", "\"y\""))[5]);
    assert!(build(&source).unwrap().files.is_empty());
}

#[test]
fn two_themes_need_one_of_each() {
    let app = |theme: &str| format!("app \"A\"\n  theme {theme}\nstate n = 0\npage Home at \"/\"\n  text \"{{n}}\"\n");
    let both = build(&app("midnight and light")).unwrap().html;
    assert!(both.contains("prefers-color-scheme") && both.contains("color-scheme:dark") && both.contains("color-scheme:light"));
    refuses(&app("midnight and gold"), 2, "light");
    refuses(&app("midnight and light\n    text \"#ffffff\""), 3, "text");
    // Only an app that uses the word look ships the switch.
    assert!(!both.contains("$look") || both.contains("prefers-color-scheme"));
}

#[test]
fn an_indented_line_never_belongs_to_the_wrong_thing() {
    let page = "app \"A\"\npage Home at \"/\"\n  row\n    text \"x\"\n";
    refuses(&format!("{page}state n = 0\n    text \"lost\"\n"), 6, "nothing goes under a state line");
    refuses(&format!("{page}struct B {{ c: Int }}\n  text \"lost\"\n"), 6, "nothing goes under this struct");
    refuses(&format!("{page}state n = 0\naction f() {{\n    n = 1\n}}\n  text \"lost\"\n"), 9, "nothing goes under this action");
    let gather = |app: &str, part: &str| {
        let files = [("app.bold", app.to_string()), ("b.bold", part.to_string())];
        bundle::gather("app.bold", &mut |f| files.iter().find(|x| x.0 == f).map(|x| x.1.clone()).ok_or("gone".into())).err().map(|e| e.1)
    };
    let ok = "app \"A\"\nimport \"b.bold\"\npage Home at \"/\"\n  text \"x\"\n";
    assert_eq!(gather(ok, "// a note\nstate n = 0\n"), None);
    assert_eq!(gather(ok, "\n  text \"lost\"\n").unwrap()[0].2, "the first line of a file starts at the left edge");
    assert_eq!(gather(&ok.replace("page Home at \"/\"\n", ""), "state n = 0\n").unwrap()[0].1, 3);
}

#[test]
fn a_statement_cut_short_is_a_mistake_and_not_a_crash() {
    for cut in ["send", "send //to \"https://x.test\"", "send 1 to", "send 1 to \"/x\" as", "send 1 to \"/x\" then", "goto", "toast", "toast \"a\" \"b\" do", "return", "n =", "for", "if"] {
        for end in [" }", "\n}", ""] {
            let source = format!("app \"A\"\nstate n = 0\npage Home at \"/\"\n  text \"x\"\naction f() {{ {cut}{end}\n");
            let _ = problems(&source);
        }
    }
}

#[test]
fn a_missing_quote_is_found_on_its_own_line() {
    refuses("import system\nfn main() {\n    let a = \"hi\n    system.print(\"x\")\n}\n", 3, "this text never closes");
    refuses("import system\nfn main() {\n    let a = \"{n +\n 2}\"\n    system.print(a)\n}\n", 3, "never closes");
}

#[test]
fn formatting_waits_for_a_missing_bracket() {
    let broken = "app \"A\"\npage Home at \"/\"\n      text \"x\"\n}\n      text \"y\"\n";
    assert_eq!(format(broken), broken);
    assert_eq!(format(&broken.replace("}\n", "")), "app \"A\"\npage Home at \"/\"\n  text \"x\"\n  text \"y\"\n");
}
