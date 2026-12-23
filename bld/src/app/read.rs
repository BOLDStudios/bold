// Reads .bold app source: indentation becomes a tree of elements, while fn,
// struct and action blocks go to the core parser. Every expression, in either
// place, is parsed by the same core parser.

use crate::lexer::{lex_at, Tok, Token};
use crate::parser::{struct_names, BinOp, Expr, FnDef, Parser, Program, Stmt, Type};
use crate::typechecker::Issue;
use std::collections::HashSet;

pub struct Source {
    pub core: Program,
    pub actions: Vec<FnDef>,
    pub cells: Vec<CellDef>,
    pub nodes: Vec<Node>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CellKind {
    State,
    /// A state that is kept on the device between visits.
    Saved,
    Derive,
    /// Data fetched from a web address. `expr` is the address.
    Load,
    /// Data everyone using the app shares, kept in BOLD Base.
    Shared,
    /// Who is signed in.
    Account,
    /// A value from the address of a page.
    Address,
}

/// `shared replies from comments where post == id take 30 every 10 seconds`
pub struct SharedDef {
    pub collection: String,
    /// Fields that must equal a value.
    pub only: Vec<(String, Expr)>,
    pub mine: bool,
    pub oldest: bool,
    pub take: i64,
    /// How often to look for changes, in milliseconds.
    pub every: i64,
}

pub struct CellDef {
    pub name: String,
    pub ty: Option<Type>,
    pub expr: Expr,
    pub kind: CellKind,
    pub line: usize,
    pub shared: Option<SharedDef>,
    /// The page this is indented under, whose address values it may use.
    pub page: Option<String>,
}

pub type EachParts = (String, Option<String>, Expr, Option<Expr>);

pub struct Node {
    pub kind: String,
    pub line: usize,
    indent: usize,
    /// The name after page, data or theme.
    pub word: Option<String>,
    /// A second name: the light theme after `and`, or the struct after `of`.
    pub other: Option<String>,
    pub texts: Vec<Expr>,
    pub clauses: Vec<Clause>,
    pub cond: Option<Expr>,
    pub each: Option<EachParts>,
    /// The parameters of a component definition.
    pub params: Vec<(String, Type)>,
    /// The values passed where a component is used.
    pub args: Option<Vec<Expr>>,
    pub children: Vec<Node>,
}

/// Words that adjust how an element looks.
pub const STYLE_WORDS: &[&str] = &["small", "strong", "center", "spread", "end", "tight", "top", "secret", "round", "bars", "trend", "only", "bright", "plain", "narrow", "auto", "loop", "reveal", "installable"];

pub enum Clause {
    Number(i64),
    Goto(String, Vec<Expr>),
    From(String),
    /// The value of a point in a chart, or how far a progress bar is.
    At(Expr),
    /// The whole that `at` is a part of.
    Of(Expr),
    /// What this shows, so it can move to the same thing on another page.
    As(Expr),
    Bind(Expr),
    Do(Stmt),
    Active(Expr),
    Disabled(Expr),
    Quiet,
    Style(&'static str),
    /// The name of a built-in icon.
    Icon(String),
    /// The picture a video or a song shows before it plays.
    Poster(Expr),
    /// The address of the words spoken in a video.
    Captions(Expr),
}

impl Clause {
    pub fn name(&self) -> &'static str {
        match self {
            Clause::Number(_) => "number",
            Clause::Goto(..) => "goto",
            Clause::At(_) => "at",
            Clause::Of(_) => "of",
            Clause::As(_) => "as",
            Clause::From(_) => "from",
            Clause::Bind(_) => "bind",
            Clause::Do(_) => "do",
            Clause::Active(_) => "active",
            Clause::Disabled(_) => "disabled",
            Clause::Style(w) => w,
            Clause::Icon(_) => "icon",
            Clause::Quiet => "quiet",
            Clause::Poster(_) => "poster",
            Clause::Captions(_) => "captions",
        }
    }
}

/// How many brackets of any kind a line opens minus how many it closes,
/// ignoring text and comments.
pub fn balance(line: &str) -> i64 {
    let mut n = 0;
    let mut in_str = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if in_str => {
                chars.next();
            }
            '"' => in_str = !in_str,
            '/' if !in_str && chars.peek() == Some(&'/') => break,
            '{' | '[' | '(' if !in_str => n += 1,
            '}' | ']' | ')' if !in_str => n -= 1,
            _ => {}
        }
    }
    n
}

/// Does this line start a block of core-language code?
pub fn starts_core(line: &str) -> bool {
    matches!(line.split_whitespace().next(), Some("fn" | "struct" | "action"))
}

/// The last line of whatever starts at `i`: a core-language block runs to its
/// closing brace, and any other line continues while a bracket is open.
pub fn chunk_end(src: &[&str], i: usize) -> usize {
    let mut depth = balance(src[i]);
    let mut opened = !starts_core(src[i]) || src[i].contains('{');
    let mut end = i;
    while depth > 0 || !opened {
        end += 1;
        if end == src.len() {
            // It never closes. Stop here so the error names this line.
            return i;
        }
        depth += balance(src[end]);
        opened = opened || src[end].contains('{');
    }
    end
}

struct Line {
    toks: Vec<Token>,
    indent: usize,
    /// For code such as an action, which is read apart: only its place counts.
    code: bool,
}

pub fn read(source: &str) -> Result<Source, Vec<Issue>> {
    let mut issues: Vec<Issue> = Vec::new();
    let mut core: Vec<Token> = Vec::new();
    let mut actions: Vec<Vec<Token>> = Vec::new();
    let mut lines: Vec<Line> = Vec::new();

    let src: Vec<&str> = source.lines().collect();
    let mut i = 0;
    while i < src.len() {
        let first = i;
        let last = chunk_end(&src, i);
        let text = src[first..=last].join("\n");
        i = last + 1;
        let mut toks = match lex_at(&text, first + 1) {
            Ok(t) => t,
            Err(e) => {
                issues.push(e);
                continue;
            }
        };
        let indent = text.chars().take_while(|c| c.is_whitespace()).map(|c| if c == '\t' { 2 } else { 1 }).sum();
        match &toks[0].tok {
            Tok::Eof => {}
            Tok::Fn | Tok::Struct | Tok::Import => {
                lines.push(Line { toks: vec![toks[0].clone()], indent, code: true });
                toks.pop();
                core.append(&mut toks);
            }
            Tok::Ident(n) if n == "action" => {
                lines.push(Line { toks: vec![toks[0].clone()], indent, code: true });
                actions.push(toks);
            }
            _ => lines.push(Line { toks, indent, code: false }),
        }
    }
    let end = src.len().max(1);
    core.push(Token { tok: Tok::Eof, line: end, first: true });
    let names = struct_names(&core);

    let program = Parser::new(core).parse_program().unwrap_or_else(|e| {
        issues.push(e);
        Program { imports: vec![], structs: vec![], fns: vec![] }
    });
    let mut action_defs = Vec::new();
    for toks in actions {
        let mut p = Parser::with_structs(toks, names.clone());
        p.next();
        match p.parse_fn_rest() {
            Ok(f) if *p.peek() == Tok::Eof => action_defs.push(f),
            Ok(_) => issues.push((p.line(), format!("unexpected {} after this action", p.peek().show()))),
            Err(e) => issues.push(e),
        }
    }

    let mut cells = Vec::new();
    let mut root: Vec<Node> = Vec::new();
    let mut open: Vec<Node> = Vec::new();
    // The last line that nothing can go under, such as a state.
    let mut whole: Option<(usize, String)> = None;
    for l in lines {
        let line = l.toks[0].line;
        if let Some((_, what)) = whole.as_ref().filter(|w| l.indent > w.0) {
            issues.push((line, format!("nothing goes under {what}. Line this up with the lines around it")));
            continue;
        }
        whole = None;
        if l.code {
            close(&mut open, &mut root, l.indent);
            let what = match &l.toks[0].tok {
                Tok::Ident(n) => n.clone(),
                other => other.show().to_string(),
            };
            whole = Some((l.indent, format!("this {what}")));
            continue;
        }
        let kind = match &l.toks[0].tok {
            Tok::Ident(n) => n.clone(),
            Tok::If => "if".into(),
            Tok::Else => "else".into(),
            other => {
                issues.push((line, format!("a line starts with an element name, found {}", other.show())));
                continue;
            }
        };
        let cell_kind = match (kind.as_str(), l.toks.get(1).map(|t| &t.tok)) {
            ("state", _) => Some(CellKind::State),
            ("derive", _) => Some(CellKind::Derive),
            ("load", _) => Some(CellKind::Load),
            ("shared", _) => Some(CellKind::Shared),
            ("saved", Some(Tok::Ident(w))) if w == "state" => Some(CellKind::Saved),
            ("saved", _) => {
                issues.push((line, "saved goes in front of a state, such as: saved state name = \"\"".into()));
                continue;
            }
            _ => None,
        };
        if let Some(kind) = cell_kind {
            whole = Some((l.indent, format!("a {} line", l.toks[0].tok.show())));
            let page = open.iter().find(|n: &&Node| n.kind == "page" && n.indent < l.indent).and_then(|n| n.word.clone());
            match cell(l.toks, &names, kind) {
                Ok(c) => cells.push(CellDef { page, ..c }),
                Err(e) => issues.push(e),
            }
            continue;
        }
        match node(kind, l.toks, l.indent, &names) {
            Ok(n) => {
                close(&mut open, &mut root, n.indent);
                if open.len() == 60 {
                    issues.push((line, "this is nested too deeply. Move part of it to another page".into()));
                    break;
                }
                open.push(n);
            }
            Err(e) => issues.push(e),
        }
    }
    close(&mut open, &mut root, 0);
    if issues.is_empty() {
        Ok(Source { core: program, actions: action_defs, cells, nodes: root })
    } else {
        issues.sort_by_key(|i| i.0);
        Err(issues)
    }
}

/// Finish every open element at this indentation or deeper.
fn close(open: &mut Vec<Node>, root: &mut Vec<Node>, indent: usize) {
    while open.last().is_some_and(|n| n.indent >= indent) {
        let done = open.pop().expect("checked");
        match open.last_mut() {
            Some(parent) => parent.children.push(done),
            None => root.push(done),
        }
    }
}

fn cell(toks: Vec<Token>, names: &HashSet<String>, kind: CellKind) -> Result<CellDef, Issue> {
    let mut p = Parser::with_structs(toks, names.clone());
    let line = p.line();
    p.next();
    if kind == CellKind::Saved {
        p.next();
    }
    if kind == CellKind::Load {
        let name = p.ident("a name after load")?;
        p.expect(Tok::Colon, ": and the type of the data, such as: load posts: [Post] from \"https://...\"")?;
        let ty = Some(p.parse_type()?);
        if !is_word(&p, "from") {
            return Err((p.line(), "expected from and a web address".into()));
        }
        p.next();
        let expr = p.parse_expr()?;
        done(&p)?;
        return Ok(CellDef { name, ty, expr, kind, line, shared: None, page: None });
    }
    if kind == CellKind::Shared {
        let name = p.ident("a name after shared")?;
        if !is_word(&p, "from") {
            return Err((p.line(), "expected from and a collection, such as: shared feed from posts".into()));
        }
        p.next();
        let mut s = SharedDef { collection: p.ident("the name of a collection after from")?, only: vec![], mine: false, oldest: false, take: 50, every: 20_000 };
        while let Tok::Ident(w) = p.peek().clone() {
            p.next();
            match w.as_str() {
                "mine" => s.mine = true,
                "oldest" => s.oldest = true,
                "newest" => s.oldest = false,
                "take" => match p.next() {
                    Tok::Int(n) if (1..=1000).contains(&n) => s.take = n,
                    _ => return Err((line, "take needs a number from 1 to 1000".into())),
                },
                "every" => {
                    s.every = duration(&mut p)?;
                    if s.every < 2000 {
                        return Err((line, "shared data can be refreshed every 2 seconds at most".into()));
                    }
                }
                "where" => equals(p.parse_expr()?, &mut s.only)?,
                w => {
                    let hint = crate::typechecker::suggest(w, ["where", "mine", "take", "every", "oldest", "newest"].into_iter());
                    return Err((line, format!("shared does not understand {}{}", w, hint)));
                }
            }
        }
        done(&p)?;
        return Ok(CellDef { name, ty: None, expr: Expr::Bool(false, line), kind, line, shared: Some(s), page: None });
    }
    let name = p.ident(if kind == CellKind::Derive { "a name after derive" } else { "a name after state" })?;
    let ty = if *p.peek() == Tok::Colon {
        p.next();
        Some(p.parse_type()?)
    } else {
        None
    };
    p.expect(Tok::Assign, "= and a value")?;
    let expr = p.parse_expr()?;
    done(&p)?;
    Ok(CellDef { name, ty, expr, kind, line, shared: None, page: None })
}

/// `post == id && kind == "reply"` as fields and the values they must have.
fn equals(e: Expr, out: &mut Vec<(String, Expr)>) -> Result<(), Issue> {
    let line = e.line();
    match e {
        Expr::Bin(BinOp::And, a, b, _) => {
            equals(*a, out)?;
            equals(*b, out)
        }
        Expr::Bin(BinOp::Eq, a, b, _) => match *a {
            Expr::Var(field, _) => {
                out.push((field, *b));
                Ok(())
            }
            _ => Err((line, "where compares a field of the collection with a value, such as: where post == id".into())),
        },
        _ => Err((line, "where compares fields with == and joins them with &&. For anything else, use .filter(...) on the value".into())),
    }
}

/// `5 seconds`, `1 minute` or `2 hours`, in milliseconds.
fn duration(p: &mut Parser) -> Result<i64, Issue> {
    let line = p.line();
    let bad = || Err((line, "expected a time such as 10 seconds, 1 minute or 2 hours".into()));
    let Tok::Int(n) = p.next() else { return bad() };
    let Tok::Ident(unit) = p.next() else { return bad() };
    let one = match unit.as_str() {
        "second" | "seconds" => 1000,
        "minute" | "minutes" => 60_000,
        "hour" | "hours" => 3_600_000,
        _ => return bad(),
    };
    if n < 1 || n > 24 * 3_600_000 / one {
        return Err((line, "a time here is between 1 second and 24 hours".into()));
    }
    Ok(n * one)
}

/// `(id: Int, name: String)` after the name of a component or page.
fn params(p: &mut Parser) -> Result<Vec<(String, Type)>, Issue> {
    let mut out = Vec::new();
    p.expect(Tok::LParen, "( after the component name, such as: component Header()")?;
    while *p.peek() != Tok::RParen {
        let name = p.ident("a parameter name")?;
        p.expect(Tok::Colon, ": and a type after the parameter name")?;
        out.push((name, p.parse_type()?));
        if *p.peek() == Tok::Comma {
            p.next();
        } else {
            break;
        }
    }
    p.expect(Tok::RParen, ") to close the parameters")?;
    Ok(out)
}

fn done(p: &Parser) -> Result<(), Issue> {
    match p.peek() {
        Tok::Eof => Ok(()),
        t => Err((p.line(), format!("unexpected {} at the end of this line", t.show()))),
    }
}

fn node(kind: String, toks: Vec<Token>, indent: usize, names: &HashSet<String>) -> Result<Node, Issue> {
    let mut p = Parser::with_structs(toks, names.clone());
    let line = p.line();
    p.next();
    let mut n = Node {
        kind,
        line,
        indent,
        word: None,
        other: None,
        texts: vec![],
        clauses: vec![],
        cond: None,
        each: None,
        params: vec![],
        args: None,
        children: vec![],
    };
    match n.kind.as_str() {
        "if" => n.cond = Some(p.parse_expr()?),
        "else" => {
            if *p.peek() == Tok::If {
                p.next();
                n.cond = Some(p.parse_expr()?);
            }
        }
        "each" => {
            let var = p.ident("a name for each item")?;
            let index = if *p.peek() == Tok::Comma {
                p.next();
                Some(p.ident("a name for the position")?)
            } else {
                None
            };
            p.expect(Tok::In, "in")?;
            let list = p.parse_expr()?;
            let key = if is_word(&p, "by") {
                p.next();
                Some(p.parse_expr()?)
            } else {
                None
            };
            n.each = Some((var, index, list, key));
        }
        "component" => {
            n.word = Some(p.ident("a name after component")?);
            n.params = params(&mut p)?;
        }
        "collection" => {
            n.word = Some(p.ident("a name after collection")?);
            if !is_word(&p, "of") {
                return Err((line, "a collection says what it holds, such as: collection posts of Post".into()));
            }
            p.next();
            n.other = Some(p.ident("a struct after of")?);
        }
        "read" | "write" => n.word = Some(p.ident(&format!("who may {}: everyone, members{}", n.kind, if n.kind == "read" { " or owner" } else { "" }))?),
        "every" => {
            n.clauses.push(Clause::Number(duration(&mut p)?));
            if !is_word(&p, "do") {
                return Err((line, "every needs something to do, such as: every 1 minute do clock = now()".into()));
            }
            p.next();
            n.clauses.push(Clause::Do(p.parse_stmt()?));
        }
        _ if *p.peek() == Tok::LParen => n.args = Some(p.parse_args()?),
        "page" | "data" | "theme" | "layout" => {
            n.word = Some(p.ident(&format!("a name after {}", n.kind))?);
            if n.kind == "theme" && is_word(&p, "and") {
                p.next();
                n.other = Some(p.ident("a second theme after and")?);
            }
            if n.kind == "page" && *p.peek() == Tok::LParen {
                n.params = params(&mut p)?;
            }
            if is_word(&p, "at") {
                p.next();
            }
            while matches!(p.peek(), Tok::Str(_) | Tok::Template(_)) {
                n.texts.push(p.parse_expr()?);
            }
            while n.kind == "page" && matches!(p.peek(), Tok::Ident(_)) {
                if is_word(&p, "icon") {
                    p.next();
                    n.clauses.push(icon(&mut p)?);
                } else if is_word(&p, "quiet") {
                    p.next();
                    n.clauses.push(Clause::Quiet);
                } else if is_word(&p, "narrow") {
                    p.next();
                    n.clauses.push(Clause::Style("narrow"));
                } else {
                    break;
                }
            }
        }
        _ => loop {
            let word = match p.peek() {
                Tok::Eof => break,
                Tok::Str(_) | Tok::Template(_) => {
                    n.texts.push(p.parse_expr()?);
                    continue;
                }
                Tok::Int(v) => {
                    n.clauses.push(Clause::Number(*v));
                    p.next();
                    continue;
                }
                Tok::Ident(w) => w.clone(),
                other => {
                    return Err((p.line(), format!("{} does not expect {} here", n.kind, other.show())));
                }
            };
            p.next();
            n.clauses.push(match word.as_str() {
                "goto" => {
                    let page = p.ident("a page name after goto")?;
                    Clause::Goto(page, if *p.peek() == Tok::LParen { p.parse_args()? } else { vec![] })
                }
                "at" => Clause::At(p.parse_expr()?),
                "of" => Clause::Of(p.parse_expr()?),
                "as" => Clause::As(p.parse_expr()?),
                "poster" => Clause::Poster(p.parse_expr()?),
                "captions" => Clause::Captions(p.parse_expr()?),
                "from" => Clause::From(p.ident("a data name after from")?),
                "bind" => Clause::Bind(p.parse_expr()?),
                "do" => Clause::Do(p.parse_stmt()?),
                "active" => Clause::Active(p.parse_expr()?),
                "disabled" => Clause::Disabled(p.parse_expr()?),
                "quiet" => Clause::Quiet,
                "icon" => icon(&mut p)?,
                w => {
                    if let Some(style) = STYLE_WORDS.iter().find(|s| **s == w) {
                        n.clauses.push(Clause::Style(style));
                        continue;
                    }
                    let known = ["goto", "from", "bind", "do", "active", "disabled", "quiet", "icon", "at", "of", "as", "poster", "captions"];
                    let mut hint = crate::typechecker::suggest(w, known.into_iter());
                    if hint.is_empty() && n.texts.is_empty() {
                        hint = format!(". To show a value, write \"{{{}}}\"", w);
                    }
                    return Err((p.line(), format!("{} does not understand {}{}", n.kind, w, hint)));
                }
            });
        },
    }
    done(&p)?;
    Ok(n)
}

/// The name after the word icon, such as "heart".
fn icon(p: &mut Parser) -> Result<Clause, Issue> {
    let line = p.line();
    match p.next() {
        Tok::Str(name) => Ok(Clause::Icon(name)),
        _ => Err((line, "icon takes the name of an icon in quotes, such as: icon \"heart\"".into())),
    }
}

fn is_word(p: &Parser, w: &str) -> bool {
    matches!(p.peek(), Tok::Ident(n) if n == w)
}
