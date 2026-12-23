// The BOLD app layer: indentation-based descriptions of an interface, with
// state, derived values and actions written in the core language.
//
//   read.rs   .bold app source -> tree of elements
//   here      tree -> checked tree (every name, type and link proven)
//   build.rs  checked tree -> one self-contained HTML file

mod build;
mod color;
mod icons;
mod install;
mod read;
pub mod words;

use crate::ir::{Ek, Ex, Piece, St, Step, Var};
use crate::parser::{self, Chunk, Expr, Seg, Stmt, Type};
use crate::typechecker::{suggest, Access, Checker, Collection, Global, GlobalKind, Issue, PageSig, Scope, KEPT_FIELDS};
pub use read::CellKind;
use read::{Clause, Node, SharedDef};
pub use read::{balance, chunk_end, starts_core};
use std::collections::HashMap;

/// How to build, for whoever is asking.
#[derive(Default, Clone)]
pub struct Options {
    /// Talk to this address in place of the app's own BOLD Base, as bld dev
    /// and the Playground do, so that trying an app never touches real data.
    pub base: Option<String>,
    /// Where each run of lines came from when the app is split across files:
    /// first line in the whole, file name, first line in that file.
    pub runs: Vec<(usize, String, usize)>,
    /// True while the app is being tried out, in bld dev or the Playground:
    /// it then does not install itself or keep a copy for later.
    pub trying: bool,
    /// Make the files of an installable app too, not only its page. Drawing
    /// its icons takes longer than everything else together.
    pub files: bool,
}

/// The gateway that BOLD Base publishes for every database.
pub const BASE_GATEWAY: &str = "https://esrgzdoaotltqfacchpq.supabase.co/functions/v1/base";

pub struct Built {
    pub html: String,
    pub name: String,
    pub pages: Vec<String>,
    /// What the app keeps in BOLD Base, for bld base.
    pub collections: Vec<Coll>,
    pub base: Option<Base>,
    /// What an installable app needs beside its page: name and contents.
    pub files: Vec<(String, Vec<u8>)>,
}

pub fn is_app(source: &str) -> bool {
    source.lines().any(|l| l.starts_with("app ") || l.starts_with("app\""))
}

/// Text holding one element's source rules.
pub struct Rule {
    pub name: &'static str,
    /// Fewest and most "strings" it takes.
    texts: (usize, usize),
    holds: bool,
    clauses: &'static [&'static str],
}

const RULES: &[Rule] = &[
    Rule { name: "hero", texts: (0, 0), holds: true, clauses: &[] },
    Rule { name: "section", texts: (0, 1), holds: true, clauses: &["reveal"] },
    Rule { name: "grid", texts: (0, 0), holds: true, clauses: &["number", "from", "reveal"] },
    Rule { name: "row", texts: (0, 0), holds: true, clauses: &["active", "spread", "end", "center", "tight", "top", "as", "goto", "reveal"] },
    Rule { name: "column", texts: (0, 0), holds: true, clauses: &["tight", "center", "as", "reveal"] },
    Rule { name: "card", texts: (0, 2), holds: true, clauses: &["active", "as", "goto", "reveal"] },
    Rule { name: "list", texts: (0, 0), holds: true, clauses: &["from", "reveal"] },
    Rule { name: "item", texts: (1, 3), holds: true, clauses: &["active"] },
    Rule { name: "title", texts: (1, 1), holds: false, clauses: &["as", "reveal"] },
    Rule { name: "subtitle", texts: (1, 1), holds: false, clauses: &["reveal"] },
    Rule { name: "heading", texts: (1, 1), holds: false, clauses: &["as", "reveal"] },
    Rule { name: "text", texts: (1, 1), holds: false, clauses: &["active", "small", "strong", "bright", "center", "as", "reveal"] },
    Rule { name: "avatar", texts: (1, 2), holds: false, clauses: &["small", "as"] },
    Rule { name: "badge", texts: (1, 1), holds: false, clauses: &["active", "as"] },
    Rule { name: "divider", texts: (0, 0), holds: false, clauses: &[] },
    Rule { name: "icon", texts: (1, 1), holds: false, clauses: &["active", "small"] },
    Rule { name: "dialog", texts: (1, 1), holds: true, clauses: &["bind"] },
    Rule { name: "tabs", texts: (1, 1), holds: true, clauses: &["bind"] },
    Rule { name: "table", texts: (1, 8), holds: true, clauses: &["reveal"] },
    Rule { name: "line", texts: (1, 8), holds: true, clauses: &["active"] },
    Rule { name: "stat", texts: (2, 2), holds: false, clauses: &["as", "reveal"] },
    Rule { name: "verse", texts: (1, 2), holds: false, clauses: &["reveal"] },
    Rule { name: "image", texts: (1, 2), holds: false, clauses: &["as", "reveal"] },
    Rule { name: "spacer", texts: (0, 0), holds: false, clauses: &["number"] },
    Rule { name: "button", texts: (1, 2), holds: false, clauses: &["goto", "do", "active", "disabled", "quiet", "plain", "small", "icon", "round"] },
    Rule { name: "link", texts: (1, 2), holds: false, clauses: &["goto", "icon", "small", "strong"] },
    Rule { name: "cta", texts: (1, 2), holds: false, clauses: &["goto", "do", "icon"] },
    Rule { name: "input", texts: (1, 1), holds: false, clauses: &["bind", "do", "disabled", "secret"] },
    Rule { name: "area", texts: (1, 1), holds: false, clauses: &["bind", "disabled"] },
    Rule { name: "check", texts: (1, 1), holds: false, clauses: &["bind", "disabled"] },
    Rule { name: "select", texts: (1, 1), holds: true, clauses: &["bind", "disabled"] },
    Rule { name: "option", texts: (1, 1), holds: false, clauses: &[] },
    Rule { name: "skeleton", texts: (0, 0), holds: false, clauses: &["number"] },
    Rule { name: "menu", texts: (1, 1), holds: true, clauses: &["icon", "round", "quiet", "plain", "small"] },
    Rule { name: "chart", texts: (1, 1), holds: true, clauses: &["bars", "trend", "reveal"] },
    Rule { name: "point", texts: (1, 2), holds: false, clauses: &["at"] },
    Rule { name: "progress", texts: (1, 2), holds: false, clauses: &["at", "of"] },
    Rule { name: "video", texts: (2, 2), holds: false, clauses: &["poster", "captions", "auto", "loop", "as", "reveal"] },
    Rule { name: "audio", texts: (2, 3), holds: false, clauses: &["poster", "loop", "as", "reveal"] },
    Rule { name: "gallery", texts: (0, 0), holds: true, clauses: &["number", "reveal"] },
    Rule { name: "search", texts: (1, 2), holds: true, clauses: &[] },
    Rule { name: "result", texts: (1, 2), holds: true, clauses: &["goto", "do", "icon"] },
    Rule { name: "reached", texts: (0, 0), holds: false, clauses: &["do"] },
    Rule { name: "photo", texts: (1, 1), holds: false, clauses: &["bind", "disabled", "icon", "quiet", "plain", "small", "round"] },
];

pub const THEMES: &[(&str, [&str; 7])] = &[
    ("gold", ["#0a0a0f", "#12121a", "#eceaf2", "#9a97a8", "#d9a94b", "#f0c975", "#0b0b10"]),
    ("midnight", ["#070b14", "#0e1424", "#e8ecf6", "#8d97ad", "#60a5fa", "#93c5fd", "#06080f"]),
    ("ember", ["#0e0806", "#1a100c", "#f4ece8", "#a89a93", "#f97316", "#fdba74", "#140a06"]),
    ("light", ["#faf9f7", "#ffffff", "#1a1820", "#6f6b7d", "#b98a2e", "#8a6620", "#0b0b10"]),
];

/// The look of an app: a built-in theme, plus anything the app changed.
pub struct Theme {
    /// background, panel, text, muted, accent, second accent, text on accent
    pub colors: [String; 7],
    /// Corner radius of cards, in pixels.
    pub radius: i64,
    pub font: Option<String>,
}

/// A server the app talks to, and the headers every request to it carries.
pub struct Server {
    pub address: String,
    pub headers: Vec<(String, Ex)>,
}

pub struct Page {
    pub name: String,
    pub route: String,
    /// Shown beside the page's name in the navigation.
    pub icon: Option<&'static str>,
    /// False for a page that the navigation leaves out.
    pub listed: bool,
    /// True for a page to read down, such as a feed: one slim column.
    pub narrow: bool,
    /// The address in pieces: fixed text, or the global a value goes into.
    pub address: Vec<Result<String, usize>>,
    pub view: Vec<View>,
}

/// A checked piece of interface.
pub enum View {
    El(Box<El>),
    /// Branches in order. The last may have no condition (else).
    If(Vec<(Option<Ex>, Vec<View>)>),
    Each { var: usize, index: Option<usize>, list: Ex, key: Option<Ex>, view: Vec<View> },
}

#[derive(Default)]
pub struct El {
    pub kind: &'static str,
    pub texts: Vec<Ex>,
    pub number: Option<i64>,
    pub href: Option<Ex>,
    /// How to read the bound value, and how to write a new one.
    pub bind: Option<(Ex, St)>,
    pub action: Option<St>,
    pub active: Option<Ex>,
    pub disabled: Option<Ex>,
    pub quiet: bool,
    pub styles: Vec<&'static str>,
    pub icon: Option<&'static str>,
    /// The value of a point or a progress bar, and the whole it is part of.
    pub at: Option<Ex>,
    pub of: Option<Ex>,
    /// What this element shows, shared with the same thing on another page.
    pub same: Option<Ex>,
    /// The picture shown before a video or a song plays.
    pub poster: Option<Ex>,
    /// Where the words spoken in a video are.
    pub captions: Option<Ex>,
    pub view: Vec<View>,
}

/// One `state`, `derive` or `load` line, checked.
pub struct Cell {
    pub name: String,
    pub kind: CellKind,
    /// The starting value, or for a load its address.
    pub value: Ex,
    /// The type of the value, or for a load the type of the data.
    pub ty: Type,
    /// The page whose address this depends on: nothing is fetched before it
    /// has been opened.
    pub page: Option<usize>,
    pub shared: Option<Shared>,
}

/// Shared data, checked.
pub struct Shared {
    pub collection: usize,
    pub only: Vec<(String, Ex)>,
    pub mine: bool,
    pub oldest: bool,
    pub take: i64,
    pub every: i64,
}

/// A collection in BOLD Base.
#[derive(Clone)]
pub struct Coll {
    pub name: String,
    /// The struct its items are, and that struct's fields.
    pub item: String,
    pub fields: Vec<(String, Type)>,
    pub read: &'static str,
    pub write: &'static str,
    /// Items may carry pictures, which are long pieces of text.
    pub photos: bool,
}

impl Coll {
    /// The most characters one text field may hold.
    pub fn longest(&self) -> usize {
        if self.photos { 400_000 } else { 5_000 }
    }

    /// The request that sets this collection up in BOLD Base.
    pub fn setup(&self) -> String {
        let own: Vec<String> =
            self.fields.iter().filter(|f| !KEPT_FIELDS.iter().any(|k| k.0 == f.0)).map(|f| crate::json::quote(&f.0)).collect();
        format!(
            "{{\"op\":\"admin.collections.upsert\",\"args\":{{\"name\":{},\"read_policy\":\"{}\",\"write_policy\":\"{}\",\"default_status\":\"published\",\"max_record_bytes\":{},\"public_rate_per_hour\":20,\"fields\":{{\"allowed\":[{}],\"max_length\":{}}}}}}}",
            crate::json::quote(&self.name),
            self.read,
            self.write,
            if self.photos { 500_000 } else { 65_536 },
            own.join(","),
            self.longest()
        )
    }
}

/// The app's connection to BOLD Base.
#[derive(Clone)]
pub struct Base {
    pub key: String,
    pub address: String,
    /// The app's BOLD One client, and whether BOLD One is the only way in.
    pub one: Option<(String, bool)>,
}

pub struct App {
    pub name: String,
    pub about: Option<String>,
    /// The look on a device set to dark, or everywhere when there is one theme.
    pub theme: Theme,
    /// The look on a device set to light, if the app has both.
    pub light: Option<Theme>,
    pub base: Option<Base>,
    pub collections: Vec<Coll>,
    /// Milliseconds between runs, and what runs.
    pub timers: Vec<(i64, St)>,
    pub keys: Vec<(String, St)>,
    pub pages: Vec<Page>,
    pub cells: Vec<Cell>,
    pub servers: Vec<Server>,
    /// Navigation down the side, as in an app, in place of along the top.
    pub sidebar: bool,
    /// Dialogs that belong to the whole app, not to one page.
    pub shared: Vec<View>,
    /// Drawn on the app's own icon, or its first letter is.
    pub icon: Option<&'static str>,
    /// True for an app that can be installed and opens without a connection.
    pub installable: bool,
    pub locals: Vec<(String, Type)>,
}

type DataSet = Vec<Vec<String>>;

struct Views<'a> {
    c: &'a mut Checker,
    scope: Scope,
    data: Vec<(String, DataSet)>,
    app_name: String,
    /// How many columns each table being filled in has.
    tables: Vec<usize>,
    components: Vec<&'a Node>,
    /// Components being filled in right now, outermost first.
    expanding: Vec<String>,
    /// What each of those was given to put in its slot.
    slots: Vec<Option<Vec<View>>>,
}

/// Sign-in, written in BOLD. It is added to an app that uses SignIn().
const SIGN_IN: &str = include_str!("signin.bold");

/// The sign-in component for this app: with BOLD One if it has a client, and
/// without email if BOLD One is the only way in.
fn sign_in(nodes: &[Node]) -> String {
    let one = nodes.iter().chain(nodes.iter().filter(|n| n.kind == "app").flat_map(|n| &n.children)).filter(|n| n.kind == "base").flat_map(|n| &n.children).next();
    let only = one.is_some_and(|n| n.clauses.iter().any(|c| matches!(c, Clause::Style("only"))));
    let mut out = String::new();
    for line in SIGN_IN.lines() {
        let (keep, line) = match line.strip_prefix('?').and_then(|l| l.split_at_checked(l.find(' ')?)) {
            Some(("one", rest)) => (one.is_some(), rest),
            Some(("both", rest)) => (one.is_some() && !only, rest),
            Some((_, rest)) => (!only, rest),
            None => (true, line),
        };
        if keep {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

fn uses(nodes: &[Node], name: &str) -> bool {
    nodes.iter().any(|n| n.args.is_some() && n.kind == name || uses(&n.children, name))
}

fn defines(nodes: &[Node], name: &str) -> bool {
    nodes.iter().any(|n| n.kind == "component" && n.word.as_deref() == Some(name) || n.kind == "app" && defines(&n.children, name))
}

pub fn compile(source: &str, options: &Options) -> Result<Built, Vec<Issue>> {
    let mut src = read::read(source)?;
    let mut c = Checker::default();
    c.app = true;

    let mut name = None;
    let mut about = None;
    let (mut own_icon, mut installable) = (None, false);
    let mut top: Vec<&Node> = Vec::new();
    if uses(&src.nodes, "SignIn") && !defines(&src.nodes, "SignIn") {
        src = read::read(&format!("{source}\n{}", sign_in(&src.nodes)))?;
    }
    for n in &src.nodes {
        if n.kind == "app" {
            if name.is_some() {
                c.issues.push((n.line, "a file describes one app. Remove the second app line".into()));
            }
            name = plain(n, 0, &mut c).or_else(|| Some("BOLD App".into()));
            about = plain(n, 1, &mut c);
            for clause in &n.clauses {
                match clause {
                    Clause::Icon(i) => match find_icon(i, n.line) {
                        Ok(i) => own_icon = Some(i),
                        Err(issue) => c.issues.push(issue),
                    },
                    Clause::Style("installable") => installable = true,
                    other => c.issues.push((n.line, format!("app does not take {}. It takes icon and installable", other.name()))),
                }
            }
            top.extend(&n.children);
        } else {
            top.push(n);
        }
    }
    if name.is_none() {
        c.issues.push((1, "every BOLD app starts with: app \"Name\"".into()));
    }

    // What everything else may refer to comes first: the base, its
    // collections, and the pages with the values in their addresses.
    let base = top.iter().find(|n| n.kind == "base").and_then(|n| read_base(n, options, &mut c));
    c.base = top.iter().any(|n| n.kind == "base");
    c.one = base.as_ref().is_some_and(|b| b.one.is_some());
    c.declare(&src.core, &src.actions);
    if c.base {
        for f in src.core.fns.iter().chain(&src.actions) {
            if ["signIn", "signUp", "signOut", "resetPassword", "signInWithBoldOne", "enterCode", "newPassword"].contains(&f.name.as_str()) {
                c.issues.push((f.line, format!("{} is built in once an app has a base. Pick another name", f.name)));
            }
        }
        for n in top.iter().filter(|n| n.kind == "base").skip(1) {
            c.issues.push((n.line, "an app has one base".into()));
        }
    }
    let mut collections: Vec<Coll> = Vec::new();
    for n in top.iter().filter(|n| n.kind == "collection") {
        if let Some(coll) = read_collection(n, &src.core.structs, &mut c) {
            if !c.base {
                c.issues.push((n.line, "a collection is kept in BOLD Base. Connect the app first: base \"bb_pk_...\"".into()));
            }
            if collections.iter().any(|k| k.name == coll.name) {
                c.issues.push((n.line, format!("collection {} is defined twice", coll.name)));
            }
            c.collections.push(Collection { name: coll.name.clone(), item: coll.item.clone() });
            collections.push(coll);
        }
    }
    let mut page_nodes: Vec<(&Node, String, String)> = Vec::new();
    for n in top.iter().filter(|n| n.kind == "page") {
        let pname = n.word.clone().unwrap_or_default();
        let address = read_address(n, &pname, &mut c);
        // Two addresses are the same if only the names of their values differ.
        let route: String = address.iter().map(|p| p.clone().unwrap_or("{}".into())).collect();
        if page_nodes.iter().any(|p| slug(&p.1) == slug(&pname)) {
            c.issues.push((n.line, format!("page {} is defined twice", pname)));
        } else if page_nodes.iter().any(|p| p.2 == route) {
            c.issues.push((n.line, format!("two pages use the address \"{}\"", route)));
        }
        if page_nodes.is_empty() && !n.params.is_empty() {
            c.issues.push((n.line, "the first page opens when the app starts, so its address cannot need a value. Put another page above it".into()));
        }
        c.pages.push(PageSig { name: pname.clone(), params: n.params.clone(), address });
        page_nodes.push((n, pname, route));
    }

    // State, derived values, loads and shared data, in order: each may use the
    // ones above. One scope for everything outside a function, so the items
    // that rules such as `d => d.won` name get their place among the app's locals.
    let mut scope = Scope::new(Type::Unit, Access::Read);
    let mut cells: Vec<Cell> = Vec::new();
    let plain_cell = |name: &str, kind, value, ty| Cell { name: name.into(), kind, value, ty, page: None, shared: None };
    let mut kept: Vec<Vec<usize>> = Vec::new();
    for (p, (n, _, _)) in page_nodes.iter().enumerate() {
        let mut ids = Vec::new();
        for (name, ty) in &n.params {
            let hidden = format!("{} of page {}", name, p);
            let zero = if *ty == Type::Int { Ek::Int(0) } else { Ek::Str(String::new()) };
            ids.push(cells.len());
            cells.push(plain_cell(&hidden, CellKind::Address, Ex { ty: ty.clone(), line: n.line, kind: zero }, ty.clone()));
            c.globals.push(Global { name: hidden, ty: ty.clone(), kind: GlobalKind::Address });
        }
        kept.push(ids);
    }
    if c.base {
        let ty = Type::Struct("Account of BOLD Base".into());
        let text = |n: &str| (n.to_string(), Type::Str);
        let flag = |n: &str| (n.to_string(), Type::Bool);
        c.add_struct(
            "Account of BOLD Base",
            vec![flag("signedIn"), flag("busy"), flag("confirmed"), text("id"), text("name"), text("email"), text("photo"), text("error"), text("notice"), flag("needsCode"), flag("newPassword")],
        );
        cells.push(plain_cell("account", CellKind::Account, Ex { ty: ty.clone(), line: 1, kind: Ek::Bool(false) }, ty.clone()));
        c.globals.push(Global { name: "account".into(), ty, kind: GlobalKind::Kept });
    }
    let two_looks = top.iter().any(|n| n.kind == "theme" && n.other.is_some());
    if two_looks && source.split(|ch: char| !ch.is_alphanumeric() && ch != '_').any(|w| w == "look") {
        cells.push(plain_cell("look", CellKind::Saved, fixed("Auto", 1), Type::Str));
        c.globals.push(Global { name: "look".into(), ty: Type::Str, kind: GlobalKind::State });
    }
    let mentions = |word: &str| source.split(|ch: char| !ch.is_alphanumeric() && ch != '_').any(|w| w == word);
    if installable && mentions("canInstall") {
        cells.push(plain_cell("canInstall", CellKind::State, Ex { ty: Type::Bool, line: 1, kind: Ek::Bool(false) }, Type::Bool));
        c.globals.push(Global { name: "canInstall".into(), ty: Type::Bool, kind: GlobalKind::Kept });
    }
    c.installable = installable;
    for cell in &src.cells {
        if c.globals.iter().any(|g| g.name == cell.name) {
            let own = match cell.name.as_str() {
                "account" if c.base => ". An app with a base already has a state called account",
                "look" if two_looks => ". An app with two themes already has a state called look",
                "canInstall" if installable => ". An installable app already has a state called canInstall",
                _ => "",
            };
            c.issues.push((cell.line, format!("{} is defined twice{}", cell.name, own)));
        }
        let owner = cell.page.as_ref().and_then(|p| page_nodes.iter().position(|n| n.1 == *p)).filter(|p| !kept[*p].is_empty());
        // Lines under a page can use the values in its address.
        let mut values = HashMap::new();
        scope.push();
        if let Some(p) = owner {
            for ((name, ty), g) in page_nodes[p].0.params.iter().zip(&kept[p]) {
                let local = scope.declare(name, ty.clone(), false);
                values.insert(local, Ex { ty: ty.clone(), line: cell.line, kind: Ek::Var(Var::Global(*g)) });
            }
        }
        if matches!(cell.kind, CellKind::State | CellKind::Saved) {
            scope.set_access(Access::Start);
        }
        let mut shared = None;
        let checked = if let Some(def) = &cell.shared {
            check_shared(def, cell.line, &collections, &mut c, &mut scope).map(|(mut s, data, holder)| {
                s.only.iter_mut().for_each(|(_, e)| put(e, &values));
                shared = Some(s);
                (Ex { ty: Type::Bool, line: cell.line, kind: Ek::Bool(false) }, data, holder)
            })
        } else {
            c.expr(&cell.expr, &mut scope).and_then(|e| {
                if cell.kind != CellKind::Load {
                    let ty = c.declared(&cell.name, &cell.ty, &e, cell.line)?;
                    return Ok((e, ty.clone(), ty));
                }
                // A load holds its data together with how the request is going.
                let data = cell.ty.clone().unwrap_or(Type::Unknown);
                c.known_type(&data, cell.line);
                if !Type::Str.fits(&e.ty) {
                    return Err((cell.line, format!("load needs a web address in quotes after from, found {}", e.ty.name())));
                }
                let holder = format!("Loaded {}", data.name());
                let field = |n: &str, t: Type| (n.to_string(), t);
                c.add_struct(
                    &holder,
                    vec![field("loading", Type::Bool), field("failed", Type::Bool), field("error", Type::Str), field("value", data.clone())],
                );
                Ok((e, data, Type::Struct(holder)))
            })
        };
        scope.set_access(Access::Read);
        scope.pop();
        let kind = match cell.kind {
            CellKind::Derive => GlobalKind::Derive,
            CellKind::Shared => GlobalKind::Kept,
            _ => GlobalKind::State,
        };
        let ty = match checked {
            Ok((mut value, ty, global)) => {
                put(&mut value, &values);
                cells.push(Cell { name: cell.name.clone(), kind: cell.kind, value, ty, page: owner, shared });
                global
            }
            Err(i) => {
                c.issues.push(i);
                cell.ty.clone().unwrap_or(Type::Unknown)
            }
        };
        c.globals.push(Global { name: cell.name.clone(), ty, kind });
    }

    let (mut theme, mut light) = (None, None);
    let mut components: Vec<&Node> = Vec::new();
    let mut servers: Vec<Server> = Vec::new();
    let mut sidebar = false;
    let mut shared_nodes: Vec<&Node> = Vec::new();
    let mut run_nodes: Vec<&Node> = Vec::new();
    let mut data = Vec::new();
    for n in top {
        match n.kind.as_str() {
            "theme" => (theme, light) = read_themes(n, &mut c),
            // Read above, before anything that refers to them.
            "base" | "collection" | "page" => {}
            "every" | "key" => run_nodes.push(n),
            "layout" => match n.word.as_deref() {
                Some("sidebar") => sidebar = true,
                Some("top") => sidebar = false,
                _ => c.issues.push((n.line, "layout takes sidebar or top".into())),
            },
            "server" => {
                // Headers often carry a key or a sign-in token, so the address
                // must be one they are safe to travel to.
                let address = plain(n, 0, &mut c).unwrap_or_default();
                let local = ["http://localhost", "http://127.0.0.1"]
                    .iter()
                    .any(|p| address.strip_prefix(p).is_some_and(|rest| rest.is_empty() || rest.starts_with([':', '/'])));
                let own = address.starts_with('/') && !address.starts_with("//") && !address.contains('\\');
                if n.texts.len() != 1 || !(address.starts_with("https://") && address.len() > 8 || local || own) {
                    c.issues.push((
                        n.line,
                        "server takes one address that starts with https://, or with / for this site, such as: server \"https://api.example.com\"".into(),
                    ));
                }
                let mut headers = Vec::new();
                for h in &n.children {
                    if h.kind != "header" || h.texts.len() != 2 {
                        c.issues.push((h.line, "a server holds header lines, such as: header \"Authorization\" \"Bearer {token}\"".into()));
                        continue;
                    }
                    let name = plain(h, 0, &mut c).unwrap_or_default();
                    if name.is_empty() || !name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_') {
                        c.issues.push((h.line, "a header name is made of letters, digits and dashes, such as \"Authorization\"".into()));
                    }
                    match c.expr(&h.texts[1], &mut scope) {
                        Ok(value) => headers.push((name, value)),
                        Err(issue) => c.issues.push(issue),
                    }
                }
                servers.push(Server { address, headers });
            }
            "component" => {
                let name = n.word.clone().unwrap_or_default();
                if !name.starts_with(|ch: char| ch.is_uppercase()) {
                    c.issues.push((n.line, format!("component names start with a capital letter, such as {}", capital(&name))));
                } else if components.iter().any(|d| d.word.as_deref() == Some(name.as_str())) {
                    c.issues.push((n.line, format!("component {} is defined twice", name)));
                } else {
                    components.push(n);
                }
                for (i, (pname, pty)) in n.params.iter().enumerate() {
                    c.known_type(pty, n.line);
                    if n.params[..i].iter().any(|p| p.0 == *pname) {
                        c.issues.push((n.line, format!("{} has two parameters named {}", name, pname)));
                    }
                }
                if n.children.is_empty() {
                    c.issues.push((n.line, format!("component {} is empty. Indent its elements under it", name)));
                }
            }
            "data" => {
                let items: DataSet = n
                    .children
                    .iter()
                    .filter_map(|i| {
                        if i.kind != "item" {
                            c.issues.push((i.line, format!("data holds item lines, found {}", i.kind)));
                            return None;
                        }
                        Some((0..i.texts.len()).filter_map(|k| plain(i, k, &mut c)).collect())
                    })
                    .collect();
                data.push((n.word.clone().unwrap_or_default(), items));
            }
            // A dialog outside the pages can be opened from any of them.
            // So can a search, which then sits in the navigation.
            "dialog" | "search" => shared_nodes.push(n),
            other => {
                let known = [
                    "page", "dialog", "search", "data", "theme", "layout", "server", "state", "derive", "load", "component", "action", "fn", "struct", "base", "collection",
                    "shared", "every", "key", "import",
                ];
                let hint = if RULES.iter().any(|r| r.name == other) || n.args.is_some() {
                    ". Elements go inside a page, indented under it".to_string()
                } else {
                    suggest(other, known.into_iter())
                };
                c.issues.push((n.line, format!("{} does not belong at the top level{}", other, hint)));
            }
        }
    }
    if page_nodes.is_empty() {
        c.issues.push((1, "no pages found. Add: page Home at \"/\"".into()));
    }

    let mut views = Views {
        c: &mut c,
        scope,
        data,
        app_name: name.clone().unwrap_or_default(),
        tables: Vec::new(),
        components,
        expanding: Vec::new(),
        slots: Vec::new(),
    };
    // Check every component by itself too, so a mistake in one that nothing
    // uses yet is still reported.
    for def in views.components.clone() {
        views.fill(def, HashMap::new(), Some(Vec::new()), "?");
    }
    let pages: Vec<Page> = page_nodes
        .iter()
        .enumerate()
        .map(|(p, (n, name, route))| {
            let icon = n.clauses.iter().find_map(|c| match c {
                Clause::Icon(i) => Some(views.icon(i, n.line)),
                _ => None,
            });
            let icon = icon.and_then(|i| i.map_err(|issue| views.c.issues.push(issue)).ok());
            views.scope.push();
            let mut values = HashMap::new();
            for ((name, ty), g) in n.params.iter().zip(&kept[p]) {
                let local = views.scope.declare(name, ty.clone(), false);
                values.insert(local, Ex { ty: ty.clone(), line: n.line, kind: Ek::Var(Var::Global(*g)) });
            }
            let mut view = views.children(&n.children, "page");
            views.scope.pop();
            put_views(&mut view, &values);
            let address = views.c.pages[p].address.iter().map(|part| part.clone().map_err(|i| kept[p][i])).collect();
            let listed = n.params.is_empty() && !n.clauses.iter().any(|c| matches!(c, Clause::Quiet));
            let narrow = n.clauses.iter().any(|c| matches!(c, Clause::Style("narrow")));
            Page { name: name.clone(), route: route.clone(), icon, listed, narrow, address, view }
        })
        .collect();
    let mut shared = Vec::new();
    let mut searches = 0;
    for n in shared_nodes {
        match views.element(n, "page") {
            Ok(mut v) => {
                if let (View::El(el), "search") = (&mut v, n.kind.as_str()) {
                    searches += 1;
                    if searches > 1 {
                        views.c.issues.push((n.line, "an app has one search beside its pages. Put the other one on a page".into()));
                    }
                    // Every page in the navigation can be found too.
                    let known = pages.iter().filter(|p| p.listed && pages.len() > 1).map(|p| {
                        let texts = vec![fixed(&p.name, n.line), fixed("Page", n.line)];
                        let icon = p.icon.or(icons::find("arrow-right"));
                        View::El(Box::new(El { kind: "result", texts, href: Some(fixed(&format!("#{}", p.route), n.line)), icon, ..El::default() }))
                    });
                    el.view.splice(0..0, known);
                }
                shared.push(v)
            }
            Err(issue) => views.c.issues.push(issue),
        }
    }
    let (mut timers, mut keys) = (Vec::new(), Vec::new());
    for n in run_nodes {
        let stmt = n.clauses.iter().find_map(|c| if let Clause::Do(s) = c { Some(s) } else { None });
        let run = match stmt {
            Some(s) => views.run(s, n.line),
            None => Err((n.line, "key needs something to do, such as: key \"n\" do adding = true".into())),
        };
        let found = run.and_then(|st| {
            if n.kind == "every" {
                let every = n.clauses.iter().find_map(|c| if let Clause::Number(v) = c { Some(*v) } else { None });
                timers.push((every.unwrap_or(1000), st));
                return Ok(());
            }
            let combo = plain(n, 0, views.c).unwrap_or_default().to_lowercase();
            let last = combo.strip_prefix("mod+").unwrap_or(&combo);
            const NAMED: [&str; 7] = ["escape", "enter", "space", "left", "right", "up", "down"];
            if n.texts.len() != 1 || last.chars().count() != 1 && !NAMED.contains(&last) {
                return Err((n.line, "key takes one key, such as \"n\", \"/\", \"escape\" or \"mod+k\" (Command on a Mac, Ctrl elsewhere)".into()));
            }
            if combo == "mod+k" && searches > 0 {
                return Err((n.line, "mod+k opens the search of this app. Pick another key".into()));
            }
            if keys.iter().any(|(k, _): &(String, St)| *k == combo) {
                return Err((n.line, format!("the key \"{}\" is used twice", combo)));
            }
            keys.push((combo, st));
            Ok(())
        });
        if let Err(issue) = found {
            views.c.issues.push(issue);
        }
    }
    let locals = views.scope.locals;
    let program = c.finish(&src.core, &src.actions)?;
    let theme = theme.unwrap_or_else(|| Theme { colors: THEMES[0].1.map(String::from), radius: 18, font: None });
    let app = App {
        name: name.unwrap_or_default(), about, theme, light, base, collections, timers, keys, pages, cells, servers, sidebar, shared, locals, installable, icon: own_icon,
    };
    let html = build::html(&app, &program, options);
    let files = if app.installable && options.files { install::files(&app, &html) } else { Vec::new() };
    Ok(Built {
        files,
        html,
        name: app.name,
        pages: app.pages.into_iter().map(|p| p.name).collect(),
        collections: app.collections,
        base: app.base,
    })
}

/// `base "bb_pk_..."`, perhaps with its own address and a BOLD One client.
fn read_base(n: &Node, options: &Options, c: &mut Checker) -> Option<Base> {
    let key = plain(n, 0, c).unwrap_or_default();
    if key.starts_with("bb_sk_") {
        c.issues.push((
            n.line,
            "this is the SECRET key of the database, and everything in an app can be read by the people who use it. Revoke it in the console at boldstudios.io/base, then use the publishable key, which starts with bb_pk_".into(),
        ));
        return None;
    }
    let real = key.strip_prefix("bb_pk_").is_some_and(|k| k.len() >= 16 && k.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_'));
    if n.texts.len() != 1 || !real && key != "dev" {
        c.issues.push((n.line, "base takes the publishable key of a BOLD Base database, which starts with bb_pk_. Until you have one, write: base \"dev\"".into()));
        return None;
    }
    let mut address = BASE_GATEWAY.to_string();
    for clause in &n.clauses {
        match clause {
            Clause::At(Expr::Str(a, _)) if a.starts_with("https://") || a.starts_with("http://localhost") || a.starts_with("http://127.0.0.1") => {
                address = a.trim_end_matches('/').to_string();
            }
            _ => c.issues.push((n.line, "after its key, base takes at and an address that starts with https://".into())),
        }
    }
    let mut one = None;
    for k in &n.children {
        let id = plain(k, 0, c).unwrap_or_default();
        if k.kind != "one" || k.texts.len() != 1 || id.is_empty() {
            c.issues.push((k.line, "under base, name the app's BOLD One client: one \"your-client-id\"".into()));
        }
        one = Some((id, k.clauses.iter().any(|c| matches!(c, Clause::Style("only")))));
    }
    if let Some(own) = &options.base {
        address = own.clone();
    } else if key == "dev" {
        c.issues.push((
            n.line,
            "base \"dev\" works in bld dev and in the Playground. To publish the app, make a database at boldstudios.io/base and put its publishable key (bb_pk_...) here".into(),
        ));
    }
    Some(Base { key, address, one })
}

/// `collection posts of Post`, with who may read and write it.
fn read_collection(n: &Node, structs: &[parser::StructDef], c: &mut Checker) -> Option<Coll> {
    let (name, item) = (n.word.clone()?, n.other.clone()?);
    if !name.chars().all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_') || name.len() > 60 {
        c.issues.push((n.line, "a collection name is made of small letters, digits and _, such as prayer_requests".into()));
        return None;
    }
    let Some(def) = structs.iter().find(|s| s.name == item) else {
        c.issues.push((n.line, format!("there is no struct named {}{}", item, suggest(&item, structs.iter().map(|s| s.name.as_str())))));
        return None;
    };
    for (field, ty) in &def.fields {
        if let Some(kept) = KEPT_FIELDS.iter().find(|k| k.0 == field && k.1 != *ty) {
            c.issues.push((def.line, format!("BOLD Base fills in {} for every item, as {}. Give this field that type, or another name", field, kept.1.name())));
        }
    }
    // Nothing is open to everyone unless the app says so.
    let (mut read, mut write, mut photos) = ("members", "members", false);
    for k in &n.children {
        match (k.kind.as_str(), k.word.as_deref()) {
            ("read", Some("everyone")) => read = "public",
            ("read", Some("members")) => read = "members",
            ("read", Some("owner")) => read = "owner",
            ("write", Some("everyone")) => write = "public",
            ("write", Some("members")) => write = "members",
            ("read", _) => c.issues.push((k.line, "read takes everyone, members or owner".into())),
            ("write", _) => c.issues.push((k.line, "write takes everyone or members. Only its owner can change or remove an item".into())),
            ("photos", None) if k.texts.is_empty() && k.clauses.is_empty() => photos = true,
            _ => c.issues.push((k.line, format!("a collection holds read, write and photos lines, found {}", k.kind))),
        }
    }
    Some(Coll { name, item, fields: def.fields.clone(), read, write, photos })
}

type SharedParts = (Shared, Type, Type);

fn check_shared(def: &SharedDef, line: usize, all: &[Coll], c: &mut Checker, scope: &mut Scope) -> Result<SharedParts, Issue> {
    let Some(collection) = all.iter().position(|k| k.name == def.collection) else {
        let hint = suggest(&def.collection, all.iter().map(|k| k.name.as_str()));
        let hint = if hint.is_empty() { format!(". Describe it above: collection {} of ...", def.collection) } else { hint };
        return Err((line, format!("there is no collection named {}{}", def.collection, hint)));
    };
    let coll = &all[collection];
    let mut only = Vec::new();
    for (field, value) in &def.only {
        let Some((_, ty)) = coll.fields.iter().find(|f| f.0 == *field && !KEPT_FIELDS.iter().any(|k| k.0 == f.0)) else {
            let hint = if field == "owner" { ". For the items of whoever is signed in, write mine".into() } else { suggest(field, coll.fields.iter().map(|f| f.0.as_str())) };
            return Err((line, format!("{} has no field to compare named {}{}", coll.item, field, hint)));
        };
        let v = c.expr(value, scope)?;
        if !ty.fits(&v.ty) {
            return Err((line, format!("{} of {} is {}, so it cannot equal {}", field, coll.item, ty.name(), v.ty.name())));
        }
        only.push((field.clone(), v));
    }
    let data = Type::List(Box::new(Type::Struct(coll.item.clone())));
    let holder = format!("Shared {}", data.name());
    let field = |n: &str, t: Type| (n.to_string(), t);
    c.add_struct(
        &holder,
        vec![
            field("loading", Type::Bool),
            field("failed", Type::Bool),
            field("error", Type::Str),
            field("value", data.clone()),
            field("total", Type::Int),
            field("more", Type::Bool),
        ],
    );
    Ok((Shared { collection, only, mine: def.mine, oldest: def.oldest, take: def.take, every: def.every }, data, Type::Struct(holder)))
}

/// The address of a page: `"/post/{id}"` is "/post/" and then the value id.
fn read_address(n: &Node, name: &str, c: &mut Checker) -> Vec<Result<String, usize>> {
    for (i, (p, ty)) in n.params.iter().enumerate() {
        if !matches!(ty, Type::Int | Type::Str) {
            c.issues.push((n.line, format!("a value in an address is an Int or a String, found {}", ty.name())));
        }
        if n.params[..i].iter().any(|q| q.0 == *p) {
            c.issues.push((n.line, format!("page {} has two values named {}", name, p)));
        }
    }
    let example = || format!("page {0}({1}: String) at \"/{2}/{{{1}}}\"", name, n.params.first().map_or("id", |p| p.0.as_str()), slug(name));
    let mut out: Vec<Result<String, usize>> = Vec::new();
    match n.texts.first() {
        None => out.push(Ok(format!("/{}", slug(name)))),
        Some(Expr::Str(s, _)) => out.push(Ok(s.clone())),
        Some(Expr::Template(chunks, line)) => {
            for ch in chunks {
                match ch {
                    Chunk::Text(t) => out.push(Ok(t.clone())),
                    Chunk::Value(Expr::Var(v, _)) if n.params.iter().any(|p| p.0 == *v) => {
                        let at = n.params.iter().position(|p| p.0 == *v).expect("found above");
                        if out.contains(&Err(at)) {
                            c.issues.push((*line, format!("{} is in this address twice", v)));
                        }
                        out.push(Err(at));
                    }
                    Chunk::Value(_) => c.issues.push((*line, format!("an address holds the values the page is given by name, such as: {}", example()))),
                }
            }
        }
        Some(e) => c.issues.push((e.line(), "a page address is text in quotes".into())),
    }
    let whole = out.windows(2).all(|w| match (&w[0], &w[1]) {
        (Ok(a), Err(_)) => a.ends_with('/'),
        (Err(_), Ok(b)) => b.starts_with('/'),
        _ => false,
    });
    if !whole || !matches!(out.first(), Some(Ok(a)) if !n.params.is_empty() && a.starts_with('/') || n.params.is_empty()) {
        c.issues.push((n.line, format!("each value fills the whole place between two slashes, such as: {}", example())));
    }
    if let Some((_, (p, _))) = n.params.iter().enumerate().find(|(i, _)| !out.contains(&Err(*i))) {
        c.issues.push((n.line, format!("the address of page {} has no place for {}. Write: {}", name, p, example())));
    }
    out
}

/// One theme, or two joined by `and`: one dark and one light.
fn read_themes(n: &Node, c: &mut Checker) -> (Option<Theme>, Option<Theme>) {
    let first = n.word.as_deref().unwrap_or("").to_lowercase();
    let Some(second) = n.other.as_ref().map(|w| w.to_lowercase()) else {
        return (Some(read_theme(n, &first, c)), None);
    };
    if (first == "light") == (second == "light") {
        c.issues.push((n.line, "two themes are one dark and one light, such as: theme midnight and light".into()));
        return (None, None);
    }
    for child in &n.children {
        if ["background", "panel", "text", "muted"].contains(&child.kind.as_str()) {
            c.issues.push((child.line, format!("{} cannot be right for a dark and a light theme at once. With two themes, change accent, radius and font", child.kind)));
            return (None, None);
        }
    }
    let (dark, light) = if first == "light" { (second, first) } else { (first, second) };
    (Some(read_theme(n, &dark, c)), Some(read_theme(n, &light, c)))
}

/// A string that must be fixed at build time, such as a page address.
fn plain(n: &Node, i: usize, c: &mut Checker) -> Option<String> {
    match n.texts.get(i) {
        Some(Expr::Str(s, _)) => Some(s.clone()),
        Some(e) => {
            c.issues.push((e.line(), "this text is fixed when the app is built, so it cannot contain {values}".into()));
            None
        }
        None => None,
    }
}

fn capital(name: &str) -> String {
    let mut c = name.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())
}

/// `theme gold`, with any lines under it that change a color, the corner
/// radius or the font. Changed colors must stay readable.
fn read_theme(n: &Node, named: &str, c: &mut Checker) -> Theme {
    let base = THEMES.iter().find(|t| t.0 == named).map(|t| t.1).unwrap_or_else(|| {
        c.issues.push((n.line, "unknown theme. Choose gold, midnight, ember or light".into()));
        THEMES[0].1
    });
    let mut t = Theme { colors: base.map(String::from), radius: 18, font: None };
    const NAMES: [&str; 5] = ["background", "panel", "text", "muted", "accent"];
    let mut changed = [0usize; 5];
    for child in &n.children {
        let line = child.line;
        if let Some(i) = NAMES.iter().position(|k| *k == child.kind) {
            match plain(child, 0, c).as_deref().and_then(color::parse) {
                Some(rgb) => {
                    t.colors[i] = color::hex(rgb);
                    changed[i] = line;
                }
                None => c.issues.push((line, format!("{} takes a color such as \"#7c5cff\"", child.kind))),
            }
        } else if child.kind == "radius" {
            match child.clauses.first() {
                Some(Clause::Number(v)) if (0..=40).contains(v) => t.radius = *v,
                _ => c.issues.push((line, "radius takes a number from 0 to 40".into())),
            }
        } else if child.kind == "font" {
            let ok = |f: &str| !f.trim().is_empty() && f.chars().all(|ch| ch.is_alphanumeric() || " ,-".contains(ch));
            match plain(child, 0, c) {
                Some(f) if ok(&f) => t.font = Some(f),
                _ => c.issues.push((line, "font takes a font name such as \"Georgia\"".into())),
            }
        } else {
            c.issues.push((line, format!("a theme takes background, panel, text, muted, accent, radius and font, found {}", child.kind)));
        }
    }
    if changed.iter().all(|l| *l == 0) {
        return t;
    }
    let rgb = |i: usize| color::parse(&t.colors[i]).expect("theme colors are valid");
    if changed[4] > 0 {
        // The second accent leans toward the text color, so it reads on the
        // background. Text on a button is whichever of dark or white is clearer.
        let second = color::mix(rgb(4), rgb(2), 0.35);
        let (dark, white) = ((11, 11, 16), (255, 255, 255));
        let on = if color::contrast(dark, rgb(4)) >= color::contrast(white, rgb(4)) { dark } else { white };
        t.colors[5] = color::hex(second);
        t.colors[6] = color::hex(on);
    }
    let rgb = |i: usize| color::parse(&t.colors[i]).expect("theme colors are valid");
    // What is read on what, the least contrast it needs, and how to say it.
    let rules = [
        (2, 0, 4.5, "text", "background"),
        (2, 1, 4.5, "text", "panel"),
        (3, 0, 3.0, "muted text", "background"),
        (5, 0, 3.0, "accent text", "background"),
    ];
    for (front, back, least, a, b) in rules {
        let line = changed[front.min(4)].max(changed[back]);
        let found = color::contrast(rgb(front), rgb(back));
        if line > 0 && found < least {
            c.issues.push((
                line,
                format!(
                    "{} {} is hard to read on {} {}: the contrast is {:.1} and it needs {}. Pick colors further apart",
                    a, t.colors[front], b, t.colors[back], found, least
                ),
            ));
        }
    }
    t
}

pub fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in s.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let t = out.trim_matches('-');
    if t.is_empty() { "page".into() } else { t.into() }
}

fn fixed(s: &str, line: usize) -> Ex {
    Ex { ty: Type::Str, line, kind: Ek::Str(s.to_string()) }
}

impl Views<'_> {
    fn children(&mut self, nodes: &[Node], parent: &str) -> Vec<View> {
        let mut out: Vec<View> = Vec::new();
        for (i, n) in nodes.iter().enumerate() {
            let result = match n.kind.as_str() {
                "if" => self.branch(n, parent).map(|b| out.push(View::If(vec![b]))),
                "else" => {
                    let after = i > 0 && matches!(nodes[i - 1].kind.as_str(), "if" | "else");
                    let b = self.branch(n, parent);
                    match (b, out.last_mut()) {
                        (Ok(b), Some(View::If(all))) if after && all.last().is_some_and(|l| l.0.is_some()) => {
                            all.push(b);
                            Ok(())
                        }
                        (Err(e), _) => Err(e),
                        _ if after && !self.c.issues.is_empty() => Ok(()),
                        _ => Err((n.line, "else must come right after an if, at the same indentation".into())),
                    }
                }
                "each" => self.each(n, parent).map(|v| out.push(v)),
                "slot" => match self.slots.last_mut() {
                    None => Err((n.line, "slot belongs inside a component. It marks where the content given to it goes".into())),
                    Some(slot) => match slot.take() {
                        Some(given) => {
                            out.extend(given);
                            Ok(())
                        }
                        None => Err((n.line, "a component can have only one slot".into())),
                    },
                },
                _ if n.args.is_some() => self.component(n, parent).map(|v| out.extend(v)),
                _ => self.element(n, parent).map(|v| out.push(v)),
            };
            if let Err(issue) = result {
                self.c.issues.push(issue);
            }
        }
        out
    }

    fn branch(&mut self, n: &Node, parent: &str) -> Result<(Option<Ex>, Vec<View>), Issue> {
        let view = self.children(&n.children, parent);
        let Some(cond) = &n.cond else { return Ok((None, view)) };
        Ok((Some(self.boolean(cond, "if")?), view))
    }

    fn boolean(&mut self, e: &Expr, what: &str) -> Result<Ex, Issue> {
        let x = self.c.expr(e, &mut self.scope)?;
        if !Type::Bool.fits(&x.ty) {
            return Err((e.line(), format!("{} needs a Bool, found {}", what, x.ty.name())));
        }
        Ok(x)
    }

    fn each(&mut self, n: &Node, parent: &str) -> Result<View, Issue> {
        let (var, index, list, key) = n.each.as_ref().expect("each is parsed with its parts");
        let l = self.c.expr(list, &mut self.scope)?;
        let item = match &l.ty {
            Type::List(t) => (**t).clone(),
            Type::Unknown => Type::Unknown,
            t => return Err((n.line, format!("each needs a list, found {}", t.name()))),
        };
        self.scope.push();
        let v = self.scope.declare(var, item, false);
        let i = index.as_ref().map(|i| self.scope.declare(i, Type::Int, false));
        let key = match key {
            None => Ok(None),
            Some(k) => self.c.expr(k, &mut self.scope).and_then(|x| match x.ty {
                Type::Int | Type::Str | Type::Unknown => Ok(Some(x)),
                t => Err((k.line(), format!("by needs an Int or String that is unique to each item, found {}", t.name()))),
            }),
        };
        let view = self.children(&n.children, parent);
        self.scope.pop();
        Ok(View::Each { var: v, index: i, list: l, key: key?, view })
    }

    /// A component in use: check what it is given, then fill in its body.
    fn component(&mut self, n: &Node, parent: &str) -> Result<Vec<View>, Issue> {
        let args = n.args.as_ref().expect("the caller checked");
        let Some(def) = self.components.iter().copied().find(|d| d.word.as_deref() == Some(n.kind.as_str())) else {
            let names = self.components.iter().filter_map(|d| d.word.as_deref());
            return Err((n.line, format!("there is no component named {}{}", n.kind, suggest(&n.kind, names))));
        };
        if self.expanding.contains(&n.kind) {
            return Err((n.line, format!("component {} uses itself, which would never end", n.kind)));
        }
        if args.len() != def.params.len() {
            return Err((n.line, format!("{} expects {} value(s), found {}", n.kind, def.params.len(), args.len())));
        }
        let mut given = Vec::new();
        for (i, (a, (_, want))) in args.iter().zip(&def.params).enumerate() {
            let x = self.c.expr(a, &mut self.scope)?;
            if !want.fits(&x.ty) {
                return Err((a.line(), format!("value {} of {} expects {}, found {}", i + 1, n.kind, want.name(), x.ty.name())));
            }
            given.push(x);
        }
        let holds = has_slot(&def.children);
        if !holds && !n.children.is_empty() {
            return Err((n.children[0].line, format!("{} has no slot, so nothing can go inside it", n.kind)));
        }
        let inside = self.children(&n.children, "");
        let values = (0..given.len()).zip(given).collect();
        Ok(self.fill(def, values, holds.then_some(inside), parent))
    }

    /// The body of a component with its parameters replaced by `values`
    /// (by position). Everything in BOLD that a view can read is pure, so
    /// writing the value in place of the name always means the same thing.
    fn fill(&mut self, def: &Node, mut values: HashMap<usize, Ex>, slot: Option<Vec<View>>, parent: &str) -> Vec<View> {
        let caller = self.scope.isolate();
        let mut by_local = HashMap::new();
        for (i, (name, ty)) in def.params.iter().enumerate() {
            let local = self.scope.declare(name, ty.clone(), false);
            if let Some(x) = values.remove(&i) {
                by_local.insert(local, x);
            }
        }
        self.slots.push(slot);
        self.expanding.push(def.word.clone().unwrap_or_default());
        let mut view = self.children(&def.children, parent);
        self.expanding.pop();
        self.slots.pop();
        self.scope.restore(caller);
        put_views(&mut view, &by_local);
        view
    }

    fn element(&mut self, n: &Node, parent: &str) -> Result<View, Issue> {
        let Some(rule) = RULES.iter().find(|r| r.name == n.kind) else {
            if self.components.iter().any(|d| d.word.as_deref() == Some(n.kind.as_str())) {
                return Err((n.line, format!("{0} is a component. Write {0}()", n.kind)));
            }
            let names = RULES.iter().map(|r| r.name).chain(["if", "else", "each"]);
            return Err((n.line, format!("there is no element named {}{}", n.kind, suggest(&n.kind, names))));
        };
        // "?" is a component checked by itself: where it will be used is not known.
        for (holders, held) in [(&["list"][..], "item"), (&["select", "tabs"], "option"), (&["table"], "line"), (&["chart"], "point"), (&["gallery"], "image"), (&["search"], "result")] {
            // A picture is as much at home outside a gallery.
            if n.kind == held && held != "image" && !holders.contains(&parent) && parent != "?" {
                return Err((n.line, format!("{} goes inside a {}", held, holders.join(" or "))));
            }
            if holders.contains(&parent) && n.kind != held {
                let holds = match parent {
                    "tabs" => "tabs hold option lines".to_string(),
                    "table" => "a table holds its rows as line lines".to_string(),
                    "chart" => "a chart holds point lines".to_string(),
                    "gallery" => "a gallery holds image lines".to_string(),
                    "search" => "a search holds result lines".to_string(),
                    _ => format!("a {} holds {} lines", parent, held),
                };
                return Err((n.line, format!("{}, found {}", holds, n.kind)));
            }
        }
        if n.kind == "line" {
            // The last cell of a line holds whatever is indented under it.
            let cells = n.texts.len() + !n.children.is_empty() as usize;
            if let Some(columns) = self.tables.last().filter(|c| **c != cells) {
                let s = |n: usize| if n == 1 { "" } else { "s" };
                return Err((n.line, format!("this line has {} cell{} but its table has {} column{}", cells, s(cells), columns, s(*columns))));
            }
        }
        let (min, max) = rule.texts;
        if n.texts.len() < min || n.texts.len() > max {
            let want = if min == max { min.to_string() } else { format!("{} to {}", min, max) };
            return Err((n.line, format!("{} takes {} text(s) in quotes, found {}", n.kind, want, n.texts.len())));
        }
        if !rule.holds && !n.children.is_empty() {
            return Err((n.children[0].line, format!("{} cannot hold other elements. Check the indentation", n.kind)));
        }

        let mut el = El {
            kind: rule.name,
            texts: Vec::new(),
            number: None,
            href: None,
            bind: None,
            action: None,
            active: None,
            disabled: None,
            quiet: false,
            styles: Vec::new(),
            icon: None,
            at: None,
            of: None,
            same: None,
            poster: None,
            captions: None,
            view: Vec::new(),
        };
        for t in &n.texts {
            el.texts.push(self.c.expr(t, &mut self.scope)?);
        }
        let mut from = None;
        for clause in &n.clauses {
            let name = clause.name();
            if !rule.clauses.contains(&name) {
                return Err((n.line, format!("{} does not take {}", n.kind, name)));
            }
            match clause {
                Clause::Number(v) => {
                    let top = match n.kind.as_str() {
                        "grid" => 12,
                        "skeleton" => 20,
                        "gallery" => 60,
                        _ => 2000,
                    };
                    if *v < 1 || *v > top {
                        return Err((n.line, format!("{} takes a number from 1 to {}", n.kind, top)));
                    }
                    el.number = Some(*v);
                }
                Clause::Quiet => el.quiet = true,
                Clause::Style(word) => el.styles.push(word),
                Clause::Icon(name) => el.icon = Some(self.icon(name, n.line)?),
                Clause::Goto(page, args) if page == "back" && args.is_empty() && !self.c.pages.iter().any(|p| p.name == "back") => {
                    el.action = Some(St::Goto(None));
                }
                Clause::Goto(page, args) => el.href = Some(self.c.address(page, args, &mut self.scope, n.line)?),
                Clause::At(e) => el.at = Some(self.number(e, &n.kind)?),
                Clause::Of(e) => el.of = Some(self.number(e, &n.kind)?),
                Clause::As(e) => {
                    let x = self.c.expr(e, &mut self.scope)?;
                    if !matches!(x.ty, Type::Str | Type::Unknown) {
                        return Err((n.line, format!("as takes text that names what this shows, such as: as \"post-{{p.id}}\", found {}", x.ty.name())));
                    }
                    el.same = Some(x);
                }
                Clause::From(set) => match self.data.iter().find(|d| d.0 == *set) {
                    Some(d) => from = Some(d.1.clone()),
                    None => {
                        let hint = suggest(set, self.data.iter().map(|d| d.0.as_str()));
                        return Err((n.line, format!("there is no data named {}{}", set, hint)));
                    }
                },
                Clause::Poster(e) => el.poster = Some(self.address(e, "poster takes the address of a picture")?),
                Clause::Captions(e) => el.captions = Some(self.address(e, "captions takes the address of a .vtt file")?),
                Clause::Active(e) => el.active = Some(self.boolean(e, "active")?),
                Clause::Disabled(e) => el.disabled = Some(self.boolean(e, "disabled")?),
                Clause::Do(stmt) => el.action = Some(self.run(stmt, n.line)?),
                Clause::Bind(target) => {
                    let want = if matches!(rule.name, "check" | "dialog") { Type::Bool } else { Type::Str };

                    el.bind = Some(self.bind(target, want, &n.kind)?);
                }
            }
        }
        if rule.name == "dialog" && el.bind.is_none() {
            return Err((n.line, "dialog needs a true or false state that says when it is open, such as: dialog \"Title\" bind showing".into()));
        }
        if rule.clauses.contains(&"bind") && el.bind.is_none() {
            return Err((n.line, format!("{0} needs a state to fill, such as: {0} \"Name\" bind name", n.kind)));
        }
        if rule.name == "icon" {
            match &el.texts[0].kind {
                Ek::Str(name) => el.icon = Some(self.icon(name, n.line)?),
                _ => return Err((n.line, "icon takes the fixed name of an icon, such as: icon \"heart\"".into())),
            }
        }
        if rule.name == "reached" && el.action.is_none() {
            return Err((n.line, "reached needs something to do, such as: reached do more feed".into()));
        }
        if el.styles.contains(&"reveal") && el.same.is_some() {
            return Err((n.line, "as and reveal both say how this comes into view. Use one of them".into()));
        }
        if rule.name == "photo" && el.icon.is_none() {
            el.icon = icons::find("image");
        }
        if el.styles.contains(&"round") && el.icon.is_none() {
            return Err((n.line, "a round button shows only an icon, so it needs one, such as: icon \"trash\"".into()));
        }
        match rule.name {
            "point" | "progress" if el.at.is_none() => {
                let example = if rule.name == "point" { "point \"Jan\" at 40" } else { "progress \"Raised\" at 40 of 100" };
                return Err((n.line, format!("{} needs a value after at, such as: {}", rule.name, example)));
            }
            "chart" if n.children.is_empty() => {
                return Err((n.line, "a chart needs points under it, such as: point \"Jan\" at 40".into()));
            }
            "chart" if el.styles.len() > 1 => return Err((n.line, "a chart is either bars or a trend".into())),
            "menu" if n.children.is_empty() => {
                return Err((n.line, "a menu needs buttons under it, such as: button \"Delete\" icon \"trash\" do remove(p)".into()));
            }
            _ => {}
        }
        if el.href.is_some() && el.action.is_some() {
            return Err((n.line, "use goto or do, not both".into()));
        }
        if rule.name == "result" && el.href.is_none() && el.action.is_none() {
            return Err((n.line, "a result opens something. Add goto Page or do action()".into()));
        }
        if matches!(rule.name, "button" | "link" | "cta") && el.href.is_none() && el.action.is_none() {
            if el.texts.len() < 2 {
                return Err((n.line, format!("this {} does nothing. Add goto Page, a web address, or do action()", n.kind)));
            }
            el.href = el.texts.pop();
        } else if matches!(rule.name, "button" | "link" | "cta") && el.texts.len() > 1 {
            return Err((n.line, format!("this {} has both a web address and a goto or do", n.kind)));
        }
        let address = match rule.name {
            "image" | "video" | "audio" => el.texts.first(),
            "avatar" => el.texts.get(1),
            _ => el.href.as_ref(),
        };
        if let Some(Ex { kind: Ek::Str(u), .. }) = address {
            if !build::safe_url(u) {
                return Err((n.line, format!("\"{}\" is not a web address this app may open", u)));
            }
        }
        if rule.name == "image" && el.texts.len() == 1 {
            el.texts.push(fixed(&self.app_name, n.line));
        }
        if rule.name == "table" {
            self.tables.push(n.texts.len());
        }
        el.view = self.children(&n.children, if matches!(rule.name, "list" | "select" | "tabs" | "table" | "chart" | "gallery" | "search") { rule.name } else { "" });
        if rule.name == "table" {
            self.tables.pop();
        }
        if rule.name == "tabs" {
            let fixed = |v: &View| matches!(v, View::El(o) if o.kind == "option" && matches!(o.texts[0].kind, Ek::Str(_)));
            if n.children.len() < 2 {
                return Err((n.line, "tabs need two or more option lines under them".into()));
            }
            if !el.view.iter().all(fixed) {
                return Err((n.line, "tabs take plain option lines with fixed text, such as: option \"All\"".into()));
            }
        }
        if rule.name == "select" {
            let fixed = |v: &View| matches!(v, View::El(o) if o.kind == "option" && matches!(o.texts[0].kind, Ek::Str(_)));
            if el.view.is_empty() || !el.view.iter().all(fixed) {
                return Err((n.line, "a select needs option lines under it, each with fixed text".into()));
            }
        }
        if let Some(rows) = from {
            let kind = if rule.name == "grid" { "card" } else { "item" };
            for row in rows {
                el.view.push(View::El(Box::new(El {
                    kind,
                    texts: row.iter().take(2).map(|t| fixed(t, n.line)).collect(),
                    ..El::default()
                })));
            }
        }
        Ok(View::El(Box::new(el)))
    }

    /// What a button, a key or a timer does: run an action, or change a state.
    fn run(&mut self, stmt: &Stmt, line: usize) -> Result<St, Issue> {
        self.scope.set_access(Access::Write);
        let st = self.c.stmt(stmt, &mut self.scope);
        self.scope.set_access(Access::Read);
        match (st?.0, stmt) {
            (s, Stmt::Assign { .. }) => Ok(s),
            (s @ St::Expr(Ex { kind: Ek::Action(..) | Ek::Print(..), .. }), _) => Ok(s),
            (s @ St::Expr(Ex { kind: Ek::Host(..), ty: Type::Unit, .. }), _) => Ok(s),
            (s @ (St::Goto(_) | St::Toast(..) | St::Write(_) | St::More(_)), _) => Ok(s),
            _ => Err((line, "do runs an action or changes a state, such as: do count = count + 1".into())),
        }
    }

    fn number(&mut self, e: &Expr, what: &str) -> Result<Ex, Issue> {
        let x = self.c.expr(e, &mut self.scope)?;
        if !matches!(x.ty, Type::Int | Type::Float | Type::Unknown) {
            return Err((e.line(), format!("{} needs a number, found {}", what, x.ty.name())));
        }
        Ok(x)
    }

    /// Check the name of an icon.
    /// An address after a word such as poster.
    fn address(&mut self, e: &Expr, what: &str) -> Result<Ex, Issue> {
        let x = self.c.expr(e, &mut self.scope)?;
        if !matches!(x.ty, Type::Str | Type::Unknown) {
            return Err((x.line, format!("{} in quotes, found {}", what, x.ty.name())));
        }
        match &x.kind {
            Ek::Str(u) if !build::safe_url(u) => Err((x.line, format!("\"{}\" is not a web address this app may open", u))),
            _ => Ok(x),
        }
    }

    fn icon(&self, name: &str, line: usize) -> Result<&'static str, Issue> {
        find_icon(name, line)
    }

    fn bind(&mut self, target: &Expr, want: Type, kind: &str) -> Result<(Ex, St), Issue> {
        let line = target.line();
        let read = self.c.expr(target, &mut self.scope)?;
        if !want.fits(&read.ty) {
            let hint = if want == Type::Str { ". Bind a String, then read it with .toInt(0) or .toFloat(0.0)" } else { "" };
            return Err((line, format!("{} fills a {}, but this is {}{}", kind, want.name(), read.ty.name(), hint)));
        }
        let (name, path) = parser::lvalue(target.clone())?;
        let Some(g) = self.c.globals.iter().position(|g| g.name == name && g.kind == GlobalKind::State) else {
            return Err((line, format!("bind needs a state, and {} is not one. For a list item, write list[index].field", name)));
        };
        let segs: Vec<Seg> = path;
        let base = self.c.globals[g].ty.clone();
        let (steps, _) = self.c.steps(&segs, base, &mut self.scope, line)?;
        let incoming = Ex { ty: want, line, kind: Ek::Incoming };
        Ok((read, St::Set(Var::Global(g), steps, incoming, line)))
    }
}

fn find_icon(name: &str, line: usize) -> Result<&'static str, Issue> {
    icons::find(name).ok_or_else(|| {
        let hint = suggest(name, icons::ICONS.iter().map(|i| i.0));
        let hint = if hint.is_empty() { ". The spec lists every icon".to_string() } else { hint };
        (line, format!("there is no icon named {}{}", name, hint))
    })
}

fn has_slot(nodes: &[Node]) -> bool {
    nodes.iter().any(|n| n.kind == "slot" || has_slot(&n.children))
}

/// Replace component parameters (locals) with the values they were given.
fn put_views(views: &mut [View], with: &HashMap<usize, Ex>) {
    if with.is_empty() {
        return;
    }
    for v in views {
        match v {
            View::El(el) => {
                el.texts.iter_mut().for_each(|t| put(t, with));
                for e in [&mut el.href, &mut el.active, &mut el.disabled, &mut el.at, &mut el.of, &mut el.same, &mut el.poster, &mut el.captions].into_iter().flatten() {
                    put(e, with);
                }
                if let Some((read, write)) = &mut el.bind {
                    put(read, with);
                    put_st(write, with);
                }
                if let Some(st) = &mut el.action {
                    put_st(st, with);
                }
                put_views(&mut el.view, with);
            }
            View::If(branches) => {
                for (cond, view) in branches {
                    if let Some(c) = cond {
                        put(c, with);
                    }
                    put_views(view, with);
                }
            }
            View::Each { list, key, view, .. } => {
                put(list, with);
                if let Some(k) = key {
                    put(k, with);
                }
                put_views(view, with);
            }
        }
    }
}

fn put(e: &mut Ex, with: &HashMap<usize, Ex>) {
    if let Ek::Var(Var::Local(i)) = e.kind {
        if let Some(x) = with.get(&i) {
            *e = x.clone();
        }
        return;
    }
    if let Ek::Template(pieces) = &mut e.kind {
        // A value that turned out to be fixed text joins the text around it,
        // so a component given plain words costs nothing when the app runs.
        let mut joined: Vec<Piece> = Vec::new();
        for mut p in pieces.drain(..) {
            if let Piece::Value(v) = &mut p {
                put(v, with);
                if let Ek::Str(text) = &v.kind {
                    p = Piece::Text(text.clone());
                }
            }
            match (joined.last_mut(), p) {
                (Some(Piece::Text(a)), Piece::Text(b)) => a.push_str(&b),
                (_, p) => joined.push(p),
            }
        }
        match joined.as_slice() {
            [] => e.kind = Ek::Str(String::new()),
            [Piece::Text(all)] => e.kind = Ek::Str(all.clone()),
            _ => *pieces = joined,
        }
        return;
    }
    match &mut e.kind {
        Ek::Neg(a) | Ek::Not(a) | Ek::Print(a) | Ek::Field(a, _) => put(a, with),
        Ek::Bin(_, a, b) | Ek::Index(a, b) => {
            put(a, with);
            put(b, with);
        }
        Ek::Call(_, all) | Ek::Action(_, all) | Ek::Host(_, all) | Ek::List(all) => all.iter_mut().for_each(|a| put(a, with)),
        Ek::Struct(_, fields) => fields.iter_mut().for_each(|f| put(&mut f.1, with)),
        Ek::Method(_, a, all) => {
            put(a, with);
            all.iter_mut().for_each(|a| put(a, with));
        }
        Ek::Query(_, list, _, rule) => {
            put(list, with);
            put(rule, with);
        }
        Ek::Int(_) | Ek::Float(_) | Ek::Str(_) | Ek::Bool(_) | Ek::Var(_) | Ek::Incoming | Ek::Template(_) => {}
    }
}

fn put_st(s: &mut St, with: &HashMap<usize, Ex>) {
    let all = |body: &mut Vec<St>| body.iter_mut().for_each(|s| put_st(s, with));
    match s {
        St::Let(_, e) | St::Expr(e) => put(e, with),
        St::Set(_, steps, e, _) => {
            for step in steps {
                if let Step::Index(i) = step {
                    put(i, with);
                }
            }
            put(e, with);
        }
        St::If(branches, els) => {
            for (c, body) in branches {
                put(c, with);
                all(body);
            }
            if let Some(body) = els {
                all(body);
            }
        }
        St::Range(_, a, b, body) => {
            put(a, with);
            put(b, with);
            all(body);
        }
        St::Each(_, _, list, body) => {
            put(list, with);
            all(body);
        }
        St::While(c, body) => {
            put(c, with);
            all(body);
        }
        St::Return(e) => {
            if let Some(e) = e {
                put(e, with);
            }
        }
        St::Goto(e) => {
            if let Some(e) = e {
                put(e, with);
            }
        }
        St::Toast(e, action) => {
            put(e, with);
            if let Some((label, run)) = action {
                put(label, with);
                put(run, with);
            }
        }
        St::Write(s) => put(&mut s.item, with),
        St::More(_) => {}
        St::Send(s) => {
            if let Some(b) = &mut s.body {
                put(b, with);
            }
            put(&mut s.url, with);
        }
    }
}
