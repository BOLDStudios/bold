// BOLD type checker: enforces strict static typing at compile time.
// Phase 3 of the bld compiler pipeline. It reports every mistake it can find
// in one pass, then hands the backends a fully resolved program (see ir.rs).

use crate::ir::{self, Ek, Ex, Fun, Host, Method, Piece, Query, Save, Send, St, Step, StructInfo, Var};
use crate::parser::{BinOp, Chunk, Expr, FnDef, Program, Seg, Stmt, StructDef, Type, UnOp, Write};
use std::collections::HashMap;

pub type Issue = (usize, String);
type TResult<T> = Result<T, Issue>;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GlobalKind {
    State,
    Derive,
    /// Shared data or the signed-in account: BOLD Base keeps it up to date.
    Kept,
    /// A value from the address of a page.
    Address,
}

/// A page, as far as `goto` needs to know it.
pub struct PageSig {
    pub name: String,
    pub params: Vec<(String, Type)>,
    /// The address in pieces: fixed text, or the number of a parameter.
    pub address: Vec<Result<String, usize>>,
}

/// A collection of shared data, and the struct its items are.
pub struct Collection {
    pub name: String,
    pub item: String,
}

/// What BOLD Base fills in for every item, for a struct that asks for it.
pub const KEPT_FIELDS: [(&str, Type); 4] = [("id", Type::Str), ("owner", Type::Str), ("created", Type::Int), ("changed", Type::Int)];

pub struct Global {
    pub name: String,
    pub ty: Type,
    pub kind: GlobalKind,
}

/// What the code being checked may do with app state.
#[derive(Clone, Copy, PartialEq)]
pub enum Access {
    /// Plain functions: pure, so they cannot see state at all.
    None,
    /// Text, conditions and derived values: may read it.
    Read,
    /// The first value of a state: may read it, and may ask for the time.
    Start,
    /// Actions and event handlers: may read and change it.
    Write,
}

struct Sig {
    name: String,
    params: Vec<Type>,
    ret: Type,
}

/// The locals of the function being checked.
pub struct Scope {
    pub locals: Vec<(String, Type)>,
    names: Vec<HashMap<String, (usize, bool)>>,
    ret: Type,
    access: Access,
}

impl Scope {
    pub fn new(ret: Type, access: Access) -> Scope {
        Scope { locals: Vec::new(), names: vec![HashMap::new()], ret, access }
    }
    pub fn push(&mut self) {
        self.names.push(HashMap::new());
    }
    pub fn pop(&mut self) {
        self.names.pop();
    }
    pub fn declare(&mut self, name: &str, ty: Type, mutable: bool) -> usize {
        let id = self.locals.len();
        self.locals.push((name.to_string(), ty));
        self.names.last_mut().unwrap().insert(name.to_string(), (id, mutable));
        id
    }
    fn find(&self, name: &str) -> Option<(usize, bool)> {
        self.names.iter().rev().find_map(|s| s.get(name).copied())
    }
    /// Hide every name in scope, as the body of a component must not see its
    /// caller's names. Give the result back to `restore`.
    pub fn isolate(&mut self) -> Vec<HashMap<String, (usize, bool)>> {
        std::mem::replace(&mut self.names, vec![HashMap::new()])
    }
    pub fn restore(&mut self, saved: Vec<HashMap<String, (usize, bool)>>) {
        self.names = saved;
    }
    pub fn set_access(&mut self, access: Access) {
        self.access = access;
    }
}

#[derive(Default)]
pub struct Checker {
    structs: Vec<StructInfo>,
    struct_ids: HashMap<String, usize>,
    fns: Vec<Sig>,
    actions: Vec<Sig>,
    pub globals: Vec<Global>,
    /// True for an app, which has a clock, pages and shared data.
    pub app: bool,
    pub pages: Vec<PageSig>,
    pub collections: Vec<Collection>,
    /// True when the app is connected to BOLD Base, and with a BOLD One client.
    pub base: bool,
    pub one: bool,
    /// The app may be put on a phone or computer.
    pub installable: bool,
    /// Fields that may be left out of a struct because the server fills them in.
    lenient: bool,
    has_system: bool,
    pub issues: Vec<Issue>,
}

impl Checker {
    /// Check a complete core-language program.
    pub fn check(prog: &Program) -> Result<ir::Program, Vec<Issue>> {
        let mut c = Checker::default();
        c.declare(prog, &[]);
        match prog.fns.iter().find(|f| f.name == "main") {
            None => c.issues.push((1, "no main function. Every BOLD program starts at fn main()".into())),
            Some(f) if !f.params.is_empty() => {
                c.issues.push((f.line, "main takes no parameters".into()))
            }
            Some(_) => {}
        }
        c.finish(prog, &[])
    }

    /// Pass 1: collect structs, functions and actions.
    pub fn declare(&mut self, prog: &Program, actions: &[FnDef]) {
        for (name, line) in &prog.imports {
            if name == "system" {
                self.has_system = true;
            } else {
                self.issues.push((*line, format!("there is no module named {}. Available: system", name)));
            }
        }
        for s in &prog.structs {
            if matches!(s.name.as_str(), "Int" | "Float" | "String" | "Bool" | "Unit") {
                self.issues.push((s.line, format!("{} is a built-in type. Pick another struct name", s.name)));
            } else if self.struct_ids.contains_key(&s.name) {
                self.issues.push((s.line, format!("struct {} is defined twice", s.name)));
            } else {
                self.struct_ids.insert(s.name.clone(), self.structs.len());
                self.structs.push(StructInfo { name: s.name.clone(), fields: s.fields.clone() });
            }
        }
        for s in &prog.structs {
            self.check_struct(s);
        }
        for (list, is_action) in [(&prog.fns[..], false), (actions, true)] {
            for f in list {
                let what = if is_action { "action" } else { "function" };
                if self.fns.iter().chain(&self.actions).any(|s| s.name == f.name) {
                    self.issues.push((f.line, format!("{} {} is defined twice", what, f.name)));
                }
                for (i, (pname, pty)) in f.params.iter().enumerate() {
                    self.known_type(pty, f.line);
                    if f.params[..i].iter().any(|(n, _)| n == pname) {
                        self.issues.push((f.line, format!("{} has two parameters named {}", f.name, pname)));
                    }
                }
                self.known_type(&f.ret, f.line);
                let sig = Sig {
                    name: f.name.clone(),
                    params: f.params.iter().map(|p| p.1.clone()).collect(),
                    ret: f.ret.clone(),
                };
                if is_action {
                    self.actions.push(sig)
                } else {
                    self.fns.push(sig)
                }
            }
        }
    }

    /// Pass 2: check every body and produce the resolved program.
    pub fn finish(mut self, prog: &Program, actions: &[FnDef]) -> Result<ir::Program, Vec<Issue>> {
        let fns = prog.fns.iter().map(|f| self.function(f, Access::None)).collect();
        let actions = actions.iter().map(|f| self.function(f, Access::Write)).collect();
        if self.issues.is_empty() {
            Ok(ir::Program { structs: self.structs, fns, actions })
        } else {
            self.issues.sort();
            self.issues.dedup();
            Err(self.issues)
        }
    }

    /// Add a struct the compiler itself defines, such as the result of a load.
    pub fn add_struct(&mut self, name: &str, fields: Vec<(String, Type)>) {
        if !self.struct_ids.contains_key(name) {
            self.struct_ids.insert(name.to_string(), self.structs.len());
            self.structs.push(StructInfo { name: name.to_string(), fields });
        }
    }

    pub fn known_type(&mut self, ty: &Type, line: usize) {
        match ty {
            Type::Struct(name) if !self.struct_ids.contains_key(name) => {
                let names = self.structs.iter().map(|s| s.name.as_str());
                let hint = suggest(name, names.chain(["Int", "Float", "String", "Bool"]));
                self.issues.push((line, format!("unknown type {}{}", name, hint)));
            }
            Type::List(t) => self.known_type(t, line),
            _ => {}
        }
    }

    fn check_struct(&mut self, s: &StructDef) {
        for (i, (fname, fty)) in s.fields.iter().enumerate() {
            self.known_type(fty, s.line);
            if s.fields[..i].iter().any(|(n, _)| n == fname) {
                self.issues.push((s.line, format!("struct {} has two fields named {}", s.name, fname)));
            }
        }
        if self.contains_struct(&s.name, &s.name, 0) {
            self.issues.push((
                s.line,
                format!("struct {0} contains itself, so it could never be finished. Use a list instead: [{0}]", s.name),
            ));
        }
    }

    fn contains_struct(&self, start: &str, target: &str, depth: usize) -> bool {
        let Some(&id) = self.struct_ids.get(start) else { return false };
        depth <= self.structs.len()
            && self.structs[id].fields.iter().any(|(_, t)| match t {
                Type::Struct(n) => n == target || self.contains_struct(n, target, depth + 1),
                _ => false,
            })
    }

    fn function(&mut self, f: &FnDef, access: Access) -> Fun {
        let mut scope = Scope::new(f.ret.clone(), access);
        for (pname, pty) in &f.params {
            scope.declare(pname, pty.clone(), false);
        }
        let (body, returns) = self.block(&f.body, &mut scope);
        if f.ret != Type::Unit && !returns {
            self.issues.push((
                f.line,
                format!("function {} declares return type {} but does not return on every path", f.name, f.ret.name()),
            ));
        }
        Fun { name: f.name.clone(), params: f.params.len(), locals: scope.locals, body }
    }

    /// Checks a block. The flag is true if it definitely returns on every path.
    fn block(&mut self, stmts: &[Stmt], scope: &mut Scope) -> (Vec<St>, bool) {
        let mut out = Vec::new();
        let mut returns = false;
        for stmt in stmts {
            match self.stmt(stmt, scope) {
                Ok((st, r)) => {
                    out.push(st);
                    returns = returns || r;
                }
                Err(issue) => {
                    self.issues.push(issue);
                    // Keep going, and keep the name known, so that one mistake
                    // does not set off a trail of others.
                    match stmt {
                        Stmt::Let { name, ty, mutable, .. } => {
                            scope.declare(name, ty.clone().unwrap_or(Type::Unknown), *mutable);
                        }
                        Stmt::Return { .. } => returns = true,
                        _ => {}
                    }
                }
            }
        }
        (out, returns)
    }

    fn inner(&mut self, stmts: &[Stmt], scope: &mut Scope) -> (Vec<St>, bool) {
        scope.push();
        let r = self.block(stmts, scope);
        scope.pop();
        r
    }

    fn condition(&mut self, e: &Expr, scope: &mut Scope, what: &str) -> TResult<Ex> {
        let c = self.expr(e, scope)?;
        if !Type::Bool.fits(&c.ty) {
            return Err((e.line(), format!("{} condition must be Bool, found {}", what, c.ty.name())));
        }
        Ok(c)
    }

    pub fn stmt(&mut self, stmt: &Stmt, scope: &mut Scope) -> TResult<(St, bool)> {
        Ok(match stmt {
            Stmt::Let { name, ty, expr, mutable, line } => {
                let e = self.expr(expr, scope)?;
                let ty = self.declared(name, ty, &e, *line)?;
                (St::Let(scope.declare(name, ty, *mutable), e), false)
            }
            Stmt::Assign { name, path, expr, line } => {
                let (var, base) = self.target(name, scope, *line)?;
                let (steps, vty) = self.steps(path, base, scope, *line)?;
                let e = self.expr(expr, scope)?;
                if !vty.fits(&e.ty) {
                    let place = if path.is_empty() { name.clone() } else { "this place".to_string() };
                    return Err((*line, format!("cannot assign {} to {}, which is {}", e.ty.name(), place, vty.name())));
                }
                (St::Set(var, steps, e, *line), false)
            }
            Stmt::If { branches, els } => {
                let mut all = true;
                let mut out = Vec::new();
                for (cond, body) in branches {
                    let c = self.condition(cond, scope, "if");
                    let (b, r) = self.inner(body, scope);
                    all = all && r;
                    match c {
                        Ok(c) => out.push((c, b)),
                        Err(i) => self.issues.push(i),
                    }
                }
                let els = els.as_ref().map(|body| {
                    let (b, r) = self.inner(body, scope);
                    all = all && r;
                    b
                });
                let returns = all && els.is_some();
                (St::If(out, els), returns)
            }
            Stmt::For { var, start, end, body, line } => {
                let s = self.expr(start, scope)?;
                let e = self.expr(end, scope)?;
                if !Type::Int.fits(&s.ty) || !Type::Int.fits(&e.ty) {
                    return Err((*line, "for range bounds must both be Int".into()));
                }
                scope.push();
                let v = scope.declare(var, Type::Int, false);
                let (b, _) = self.block(body, scope);
                scope.pop();
                (St::Range(v, s, e, b), false)
            }
            Stmt::Each { var, index, list, body, line } => {
                let l = self.expr(list, scope)?;
                let item = match &l.ty {
                    Type::List(t) => (**t).clone(),
                    Type::Unknown => Type::Unknown,
                    other => {
                        return Err((*line, format!("for needs a list or a range like 0..5, found {}", other.name())))
                    }
                };
                scope.push();
                let v = scope.declare(var, item, false);
                let i = index.as_ref().map(|n| scope.declare(n, Type::Int, false));
                let (b, _) = self.block(body, scope);
                scope.pop();
                (St::Each(v, i, l, b), false)
            }
            Stmt::While { cond, body } => {
                let c = self.condition(cond, scope, "while")?;
                let (b, _) = self.inner(body, scope);
                (St::While(c, b), false)
            }
            Stmt::Return { expr, line } => {
                let e = match expr {
                    Some(e) => Some(self.expr(e, scope)?),
                    None => None,
                };
                let found = e.as_ref().map_or(Type::Unit, |e| e.ty.clone());
                if !scope.ret.fits(&found) {
                    return Err((
                        *line,
                        format!("return type mismatch: function returns {}, found {}", scope.ret.name(), found.name()),
                    ));
                }
                (St::Return(e), true)
            }
            Stmt::ExprStmt(e) => (St::Expr(self.expr(e, scope)?), false),
            Stmt::Goto { page, args, line } => {
                self.only_actions(scope, "goto", *line)?;
                if page == "back" && args.is_empty() && !self.pages.iter().any(|p| p.name == "back") {
                    return Ok((St::Goto(None), false));
                }
                (St::Goto(Some(self.address(page, args, scope, *line)?)), false)
            }
            Stmt::Toast { text, action, line } => {
                self.only_actions(scope, "toast", *line)?;
                let text = self.words(text, scope, "toast")?;
                let action = match action {
                    None => None,
                    Some((label, run)) => {
                        let label = self.words(label, scope, "the button of a toast")?;
                        match self.stmt(run, scope)?.0 {
                            St::Expr(run @ Ex { kind: Ek::Action(..), .. }) => Some((label, run)),
                            _ => return Err((*line, "the button of a toast runs an action, such as: do restore(post)".into())),
                        }
                    }
                };
                (St::Toast(text, action), false)
            }
            Stmt::More(name, line) => {
                self.only_actions(scope, "more", *line)?;
                match self.globals.iter().position(|g| g.name == *name) {
                    Some(g) if matches!(&self.globals[g].ty, Type::Struct(s) if s.starts_with("Shared ")) => (St::More(g), false),
                    _ => return Err((*line, format!("more shows the next page of shared data, and {} is not shared data", name))),
                }
            }
            Stmt::Write { kind, item, to, then, els, line } => {
                let word = match kind {
                    Write::Add => "add",
                    Write::Change => "change",
                    Write::Remove => "remove",
                };
                self.only_actions(scope, word, *line)?;
                let Some(collection) = self.collections.iter().position(|c| c.name == *to) else {
                    let hint = if self.collections.is_empty() {
                        format!(". Describe it first: collection {} of ...", to)
                    } else {
                        suggest(to, self.collections.iter().map(|c| c.name.as_str()))
                    };
                    return Err((*line, format!("there is no collection named {}{}", to, hint)));
                };
                let want = Type::Struct(self.collections[collection].item.clone());
                self.lenient = *kind == Write::Add;
                let found = self.expr(item, scope);
                self.lenient = false;
                let item = found?;
                let by_id = *kind == Write::Remove && item.ty == Type::Str;
                if !want.fits(&item.ty) && !by_id {
                    return Err((*line, format!("{} holds {}, but this is {}", to, want.name(), item.ty.name())));
                }
                let has_id = self.structs.iter().any(|s| Type::Struct(s.name.clone()) == want && s.fields.iter().any(|f| f.0 == "id"));
                if *kind != Write::Add && !has_id && !by_id {
                    return Err((*line, format!("to {} one, {} needs a field that says which it is. Add: id: String", word, want.name())));
                }
                let then = match then {
                    None => None,
                    Some(name) => {
                        let i = self.outcome(name, "then", *line)?;
                        match self.actions[i].params.as_slice() {
                            [] => Some((i, false)),
                            [t] if t.fits(&want) && *kind != Write::Remove => Some((i, true)),
                            _ => return Err((*line, format!("{} runs with the saved {}, or with nothing", name, want.name()))),
                        }
                    }
                };
                let els = self.failure(els, *line)?;
                (St::Write(Box::new(Save { kind: *kind, collection, item, then, els })), false)
            }
            Stmt::Send { body, to, method, then, els, line } => {
                if scope.access != Access::Write {
                    return Err((*line, "send works inside an action of an app".into()));
                }
                let body = match body {
                    Some(b) => {
                        let x = self.expr(b, scope)?;
                        if x.ty == Type::Unit {
                            return Err((b.line(), "there is nothing to send here. Give send a value".into()));
                        }
                        Some(x)
                    }
                    None => None,
                };
                let url = self.expr(to, scope)?;
                if !Type::Str.fits(&url.ty) {
                    return Err((to.line(), format!("send needs a web address in quotes after to, found {}", url.ty.name())));
                }
                const METHODS: [&str; 4] = ["POST", "PUT", "PATCH", "DELETE"];
                let method = match method {
                    None => "POST",
                    Some(m) => *METHODS.iter().find(|k| k.eq_ignore_ascii_case(m)).ok_or_else(|| {
                        (*line, format!("as takes \"POST\", \"PUT\", \"PATCH\" or \"DELETE\", found \"{}\". To read data, use load", m))
                    })?,
                };
                let then = match then {
                    None => None,
                    Some(name) => {
                        let i = self.outcome(name, "then", *line)?;
                        match self.actions[i].params.as_slice() {
                            [] => Some((i, None)),
                            [answer] => Some((i, Some(answer.clone()))),
                            _ => return Err((*line, format!("{} runs with the server's answer, so it takes one value at most", name))),
                        }
                    }
                };
                let els = self.failure(els, *line)?;
                (St::Send(Box::new(Send { body, url, method, then, els })), false)
            }
        })
    }

    fn only_actions(&self, scope: &Scope, word: &str, line: usize) -> TResult<()> {
        if scope.access == Access::Write {
            return Ok(());
        }
        Err((line, format!("{} works inside an action of an app", word)))
    }

    /// The action named after then or else.
    fn outcome(&self, name: &str, word: &str, line: usize) -> TResult<usize> {
        self.actions.iter().position(|a| a.name == name).ok_or_else(|| {
            let names = self.actions.iter().map(|a| a.name.as_str());
            (line, format!("{} needs an action to run, and there is none named {}{}", word, name, suggest(name, names)))
        })
    }

    fn failure(&self, els: &Option<String>, line: usize) -> TResult<Option<usize>> {
        let Some(name) = els else { return Ok(None) };
        let i = self.outcome(name, "else", line)?;
        match self.actions[i].params.as_slice() {
            [] | [Type::Str] => Ok(Some(i)),
            _ => Err((line, format!("{} runs with the reason as a String, or with nothing", name))),
        }
    }

    /// Text to show.
    fn words(&mut self, e: &Expr, scope: &mut Scope, what: &str) -> TResult<Ex> {
        let x = self.expr(e, scope)?;
        if !Type::Str.fits(&x.ty) {
            return Err((e.line(), format!("{} says something in quotes, found {}", what, x.ty.name())));
        }
        Ok(x)
    }

    /// The address of a page, with its values filled in.
    pub fn address(&mut self, page: &str, args: &[Expr], scope: &mut Scope, line: usize) -> TResult<Ex> {
        let Some(at) = self.pages.iter().position(|p| p.name == page) else {
            let hint = suggest(page, self.pages.iter().map(|p| p.name.as_str()));
            return Err((line, format!("there is no page named {}{}", page, hint)));
        };
        let want: Vec<Type> = self.pages[at].params.iter().map(|p| p.1.clone()).collect();
        if args.is_empty() && !want.is_empty() {
            let names: Vec<&str> = self.pages[at].params.iter().map(|p| p.0.as_str()).collect();
            return Err((line, format!("page {0} needs {1}, such as: goto {0}({1})", page, names.join(", "))));
        }
        let values = self.args(page, args, &want, scope, line)?;
        let text = |t: String| Piece::Text(t);
        let mut pieces = vec![text("#".into())];
        for part in &self.pages[at].address {
            pieces.push(match part {
                Ok(fixed) => text(fixed.clone()),
                Err(i) => {
                    let v = values[*i].clone();
                    let safe = if v.ty == Type::Str { Ex { ty: Type::Str, line, kind: Ek::Method(Method::Encoded, Box::new(v), vec![]) } } else { v };
                    Piece::Value(safe)
                }
            });
        }
        if values.is_empty() {
            let whole = pieces.iter().map(|p| if let Piece::Text(t) = p { t.as_str() } else { "" }).collect();
            return Ok(Ex { ty: Type::Str, line, kind: Ek::Str(whole) });
        }
        // Neighbouring pieces of fixed text become one.
        let mut joined: Vec<Piece> = Vec::new();
        for p in pieces {
            match (joined.last_mut(), p) {
                (Some(Piece::Text(a)), Piece::Text(b)) => a.push_str(&b),
                (_, p) => joined.push(p),
            }
        }
        Ok(Ex { ty: Type::Str, line, kind: Ek::Template(joined) })
    }

    /// Functions that every app has: the clock, and accounts once it has a base.
    fn host(&mut self, name: &str, args: &[Expr], scope: &mut Scope, line: usize) -> TResult<Option<(Type, Ek)>> {
        use Type::{Int, Str};
        let (host, params, ret) = match name {
            "now" => (Host::Now, vec![], Int),
            "date" => (Host::Date, vec![Int], Str),
            "time" => (Host::Time, vec![Int], Str),
            "ago" => (Host::Ago, vec![Int, Int], Str),
            "signIn" => (Host::SignIn, vec![Str, Str], Type::Unit),
            "signUp" => (Host::SignUp, vec![Str, Str, Str], Type::Unit),
            "signOut" => (Host::SignOut, vec![], Type::Unit),
            "resetPassword" => (Host::ResetPassword, vec![Str], Type::Unit),
            "enterCode" => (Host::EnterCode, vec![Str], Type::Unit),
            "newPassword" => (Host::NewPassword, vec![Str], Type::Unit),
            "changePassword" => (Host::ChangePassword, vec![Str, Str], Type::Unit),
            "rename" => (Host::Rename, vec![Str], Type::Unit),
            "signInWithBoldOne" => (Host::One, vec![], Type::Unit),
            "installApp" => (Host::Install, vec![], Type::Unit),
            _ => return Ok(None),
        };
        let account = ret == Type::Unit;
        if !self.app {
            return if account { Ok(None) } else { Err((line, format!("{}() works in apps, not in a program", name))) };
        }
        if host == Host::Install && !self.installable {
            return Err((line, "installApp() works once the app may be installed. Add the word to its first line: app \"Name\" installable".into()));
        }
        if account && host != Host::Install && !self.base {
            return Err((line, format!("{}() needs accounts. Connect the app to BOLD Base first: base \"bb_pk_...\"", name)));
        }
        if host == Host::One && !self.one {
            return Err((line, "signInWithBoldOne() needs the app's BOLD One client. Under base, add: one \"your-client-id\"".into()));
        }
        if account && scope.access != Access::Write {
            return Err((line, format!("{} works inside an action, or after do", name)));
        }
        if host == Host::Now && !matches!(scope.access, Access::Write | Access::Start) {
            return Err((
                line,
                "now() changes by itself, so nothing would know to show the new time. Keep it in a state and refresh that: every 1 minute do clock = now()".into(),
            ));
        }
        let args = self.args(name, args, &params, scope, line)?;
        Ok(Some((ret, Ek::Host(host, args))))
    }

    /// The type a new name gets, from its annotation or its first value.
    pub fn declared(&mut self, name: &str, ty: &Option<Type>, e: &Ex, line: usize) -> TResult<Type> {
        if e.ty == Type::Unit {
            return Err((line, format!("cannot assign a Unit value to {}", name)));
        }
        match ty {
            Some(t) => {
                self.known_type(t, line);
                if !t.fits(&e.ty) {
                    return Err((line, format!("{} is declared as {} but assigned a {}", name, t.name(), e.ty.name())));
                }
                Ok(t.clone())
            }
            None if e.ty != Type::Unknown && !e.ty.known() => {
                Err((line, format!("{0} needs a type, because the list is empty. For example {0}: [Int] = []", name)))
            }
            None => Ok(e.ty.clone()),
        }
    }

    /// Resolve the variable on the left of an assignment.
    fn target(&self, name: &str, scope: &Scope, line: usize) -> TResult<(Var, Type)> {
        if let Some((id, mutable)) = scope.find(name) {
            if !mutable {
                return Err((
                    line,
                    format!("{} is immutable (declared with let). Declare it with mut to allow reassignment", name),
                ));
            }
            return Ok((Var::Local(id), scope.locals[id].1.clone()));
        }
        if let Some(i) = self.globals.iter().position(|g| g.name == name) {
            let g = &self.globals[i];
            if name == "canInstall" && g.kind == GlobalKind::Kept {
                return Err((line, "canInstall is true while this device can install the app, so it cannot be set here. Use installApp()".into()));
            }
            if g.kind == GlobalKind::Kept {
                let how = if name == "account" { "Use signIn, signOut or rename" } else { "Use add, change or remove" };
                return Err((line, format!("BOLD Base keeps {} up to date, so it cannot be set here. {}", name, how)));
            }
            if g.kind == GlobalKind::Address {
                return Err((line, format!("{} comes from the address of the page. Use goto to open another", name)));
            }
            if g.kind == GlobalKind::Derive {
                return Err((line, format!("{} is derived, so it updates by itself. Change the state it comes from", name)));
            }
            if scope.access != Access::Write {
                return Err((line, format!("state {} can only change inside an action", name)));
            }
            return Ok((Var::Global(i), g.ty.clone()));
        }
        Err((line, self.unknown_name(name, scope)))
    }

    pub fn steps(&mut self, path: &[Seg], base: Type, scope: &mut Scope, line: usize) -> TResult<(Vec<Step>, Type)> {
        let mut ty = base;
        let mut out = Vec::new();
        for seg in path {
            match seg {
                Seg::Field(f) => {
                    let (i, t) = self.field(&ty, f, line)?;
                    out.push(Step::Field(i, f.clone()));
                    ty = t;
                }
                Seg::Index(i) => {
                    let i = self.int(i, scope, "a list index")?;
                    ty = match ty {
                        Type::List(t) => *t,
                        Type::Unknown => Type::Unknown,
                        other => return Err((line, format!("{} is not a list, so it has no [index]", other.name()))),
                    };
                    out.push(Step::Index(i));
                }
            }
        }
        Ok((out, ty))
    }

    fn field(&self, ty: &Type, field: &str, line: usize) -> TResult<(usize, Type)> {
        match ty {
            Type::Struct(name) => {
                let Some(&id) = self.struct_ids.get(name) else { return Ok((0, Type::Unknown)) };
                let fields = &self.structs[id].fields;
                fields.iter().position(|(n, _)| n == field).map(|i| (i, fields[i].1.clone())).ok_or_else(|| {
                    let hint = suggest(field, fields.iter().map(|f| f.0.as_str()));
                    (line, format!("struct {} has no field named {}{}", name, field, hint))
                })
            }
            Type::Unknown => Ok((0, Type::Unknown)),
            Type::List(_) | Type::Str if field == "length" => {
                Err((line, "length is a method. Write .length()".into()))
            }
            other => Err((line, format!("{} is not a struct, cannot access field {}", other.name(), field))),
        }
    }

    fn unknown_name(&self, name: &str, scope: &Scope) -> String {
        if self.globals.iter().any(|g| g.name == name) {
            return format!("a fn cannot see the state {}. Pass it in as a parameter, or use an action", name);
        }
        let locals = scope.names.iter().flat_map(|s| s.keys().map(|k| k.as_str()));
        let globals = self.globals.iter().map(|g| g.name.as_str());
        format!("unknown variable {}{}", name, suggest(name, locals.chain(globals)))
    }

    fn int(&mut self, e: &Expr, scope: &mut Scope, what: &str) -> TResult<Ex> {
        let i = self.expr(e, scope)?;
        if !Type::Int.fits(&i.ty) {
            return Err((e.line(), format!("{} must be Int, found {}", what, i.ty.name())));
        }
        Ok(i)
    }

    pub fn expr(&mut self, e: &Expr, scope: &mut Scope) -> TResult<Ex> {
        let line = e.line();
        let (ty, kind) = match e {
            Expr::Int(v, _) => (Type::Int, Ek::Int(*v)),
            Expr::Float(v, _) => (Type::Float, Ek::Float(*v)),
            Expr::Str(s, _) => (Type::Str, Ek::Str(s.clone())),
            Expr::Bool(b, _) => (Type::Bool, Ek::Bool(*b)),
            Expr::Var(name, _) => {
                if let Some((id, _)) = scope.find(name) {
                    (scope.locals[id].1.clone(), Ek::Var(Var::Local(id)))
                } else {
                    match self.globals.iter().position(|g| g.name == *name) {
                        Some(i) if scope.access != Access::None => {
                            (self.globals[i].ty.clone(), Ek::Var(Var::Global(i)))
                        }
                        _ => return Err((line, self.unknown_name(name, scope))),
                    }
                }
            }
            Expr::Unary(UnOp::Neg, inner, _) => {
                let i = self.expr(inner, scope)?;
                if !matches!(i.ty, Type::Int | Type::Float | Type::Unknown) {
                    return Err((line, format!("cannot negate a {}", i.ty.name())));
                }
                (i.ty.clone(), Ek::Neg(Box::new(i)))
            }
            Expr::Unary(UnOp::Not, inner, _) => {
                let i = self.expr(inner, scope)?;
                if !Type::Bool.fits(&i.ty) {
                    return Err((line, format!("! needs a Bool, found {}", i.ty.name())));
                }
                (Type::Bool, Ek::Not(Box::new(i)))
            }
            Expr::Bin(op, l, r, _) => {
                let l = self.expr(l, scope)?;
                let r = self.expr(r, scope)?;
                let ty = bin_type(*op, &l.ty, &r.ty).map_err(|m| (line, m))?;
                (ty, Ek::Bin(*op, Box::new(l), Box::new(r)))
            }
            Expr::Call(name, args, _) => {
                if let Some(i) = self.fns.iter().position(|f| f.name == *name) {
                    let (params, ret) = (self.fns[i].params.clone(), self.fns[i].ret.clone());
                    (ret, Ek::Call(i, self.args(name, args, &params, scope, line)?))
                } else if let Some(i) = self.actions.iter().position(|f| f.name == *name) {
                    if scope.access != Access::Write {
                        return Err((
                            line,
                            format!("{} is an action, so only another action or a button's do can run it", name),
                        ));
                    }
                    let (params, ret) = (self.actions[i].params.clone(), self.actions[i].ret.clone());
                    (ret, Ek::Action(i, self.args(name, args, &params, scope, line)?))
                } else if let Some(host) = self.host(name, args, scope, line)? {
                    host
                } else {
                    let names = self.fns.iter().chain(&self.actions).map(|f| f.name.as_str());
                    let own: &[&str] = if self.base {
                        &["signIn", "signUp", "signOut", "resetPassword", "changePassword", "rename", "enterCode", "newPassword"]
                    } else {
                        &[]
                    };
                    return Err((line, format!("unknown function {}{}", name, suggest(name, names.chain(own.iter().copied())))));
                }
            }
            Expr::ModCall(_, method, args, _) => {
                if !self.has_system {
                    return Err((line, "the system module is not imported. Add: import system".into()));
                }
                if method != "print" {
                    return Err((line, format!("the system module has no function named {}", method)));
                }
                if args.len() != 1 {
                    return Err((line, "system.print expects exactly one argument".into()));
                }
                (Type::Unit, Ek::Print(Box::new(self.expr(&args[0], scope)?)))
            }
            Expr::Field(base, field, _) => {
                let b = self.expr(base, scope)?;
                let (i, t) = self.field(&b.ty, field, line)?;
                (t, Ek::Field(Box::new(b), i))
            }
            Expr::StructLit(name, fields, _) => {
                let &id = self
                    .struct_ids
                    .get(name)
                    .ok_or_else(|| (line, format!("unknown struct {}", name)))?;
                let def = self.structs[id].fields.clone();
                // Only the item itself, not a struct inside one of its fields.
                let lenient = std::mem::take(&mut self.lenient);
                let mut out: Vec<(usize, Ex)> = Vec::new();
                for (fname, fexpr) in fields {
                    let (i, want) = self.field(&Type::Struct(name.clone()), fname, fexpr.line())?;
                    if out.iter().any(|(j, _)| *j == i) {
                        return Err((fexpr.line(), format!("field {} is given twice", fname)));
                    }
                    let v = self.expr(fexpr, scope)?;
                    if !want.fits(&v.ty) {
                        return Err((
                            fexpr.line(),
                            format!("field {} of {} expects {}, found {}", fname, name, want.name(), v.ty.name()),
                        ));
                    }
                    out.push((i, v));
                }
                if lenient {
                    // The server fills these in, so they need not be written.
                    for (i, (fname, fty)) in def.iter().enumerate() {
                        let kept = KEPT_FIELDS.iter().any(|k| k.0 == fname && k.1 == *fty);
                        if kept && !out.iter().any(|(j, _)| *j == i) {
                            out.push((i, Ex { ty: fty.clone(), line, kind: if *fty == Type::Int { Ek::Int(0) } else { Ek::Str(String::new()) } }));
                        }
                    }
                }
                let missing: Vec<&str> = (0..def.len())
                    .filter(|i| !out.iter().any(|(j, _)| j == i))
                    .map(|i| def[i].0.as_str())
                    .collect();
                if !missing.is_empty() {
                    return Err((line, format!("{} is missing {}", name, missing.join(", "))));
                }
                (Type::Struct(name.clone()), Ek::Struct(id, out))
            }
            Expr::Template(chunks, _) => {
                let mut out = Vec::new();
                for c in chunks {
                    out.push(match c {
                        Chunk::Text(t) => Piece::Text(t.clone()),
                        Chunk::Value(v) => {
                            let x = self.expr(v, scope)?;
                            if matches!(x.ty, Type::Unit | Type::Struct(_) | Type::List(_)) {
                                return Err((
                                    v.line(),
                                    format!("cannot place a {} inside text. Use one of its fields or .length()", x.ty.name()),
                                ));
                            }
                            Piece::Value(x)
                        }
                    });
                }
                (Type::Str, Ek::Template(out))
            }
            Expr::List(items, _) => {
                let mut ty = Type::Unknown;
                let mut out = Vec::new();
                for it in items {
                    let x = self.expr(it, scope)?;
                    if x.ty == Type::Unit {
                        return Err((it.line(), "a list item needs a value".into()));
                    }
                    if !ty.fits(&x.ty) {
                        return Err((
                            it.line(),
                            format!("every item in a list has the same type. Expected {}, found {}", ty.name(), x.ty.name()),
                        ));
                    }
                    if !ty.known() {
                        ty = x.ty.clone();
                    }
                    out.push(x);
                }
                (Type::List(Box::new(ty)), Ek::List(out))
            }
            Expr::Index(base, i, _) => {
                let b = self.expr(base, scope)?;
                let i = self.int(i, scope, "a list index")?;
                let t = match &b.ty {
                    Type::List(t) => (**t).clone(),
                    Type::Unknown => Type::Unknown,
                    other => return Err((line, format!("{} is not a list, so it has no [index]", other.name()))),
                };
                (t, Ek::Index(Box::new(b), Box::new(i)))
            }
            Expr::Method(base, name, args, _) => {
                let b = self.expr(base, scope)?;
                let query = match name.as_str() {
                    "filter" => Some(Query::Filter),
                    "map" => Some(Query::Map),
                    "sortBy" => Some(Query::SortBy),
                    "any" => Some(Query::Any),
                    "all" => Some(Query::All),
                    "count" => Some(Query::Count),
                    "sum" => Some(Query::Sum),
                    _ => None,
                };
                if b.ty == Type::Unknown {
                    (Type::Unknown, Ek::Bool(false))
                } else if let (Type::List(item), Some(q)) = (&b.ty, query) {
                    // The rule is checked with the item's name in scope, typed
                    // as one item of the list.
                    let [Expr::Lambda(item_name, rule, _)] = args.as_slice() else {
                        return Err((line, format!("{0} takes a rule for one item, such as: .{0}(item => ...)", name)));
                    };
                    scope.push();
                    let slot = scope.declare(item_name, (**item).clone(), false);
                    let rule = self.expr(rule, scope);
                    scope.pop();
                    let rule = rule?;
                    let found = rule.ty.name();
                    let needs = |what: &str| Err((rule.line, format!("the rule for {} gives {}, found {}", name, what, found)));
                    let ty = match q {
                        Query::Filter | Query::Any | Query::All | Query::Count if !Type::Bool.fits(&rule.ty) => {
                            return needs("true or false (a Bool)")
                        }
                        Query::Filter => b.ty.clone(),
                        Query::Any | Query::All => Type::Bool,
                        Query::Count => Type::Int,
                        Query::Map if rule.ty == Type::Unit => return needs("a value"),
                        Query::Map => Type::List(Box::new(rule.ty.clone())),
                        Query::SortBy if !matches!(rule.ty, Type::Int | Type::Float | Type::Str | Type::Unknown) => {
                            return needs("what to sort by: an Int, a Float or a String")
                        }
                        Query::SortBy => b.ty.clone(),
                        Query::Sum if !matches!(rule.ty, Type::Int | Type::Float | Type::Unknown) => {
                            return needs("a number to add up: an Int or a Float")
                        }
                        Query::Sum => rule.ty.clone(),
                    };
                    (ty, Ek::Query(q, Box::new(b), slot, Box::new(rule)))
                } else {
                    let (m, params, ret) = method(&b.ty, name).map_err(|msg| (line, msg))?;
                    let out = self.args(name, args, &params, scope, line)?;
                    let ret = match (m, &b.ty, out.first()) {
                        (Method::Add, t, Some(a)) if !t.known() => Type::List(Box::new(a.ty.clone())),
                        _ => ret,
                    };
                    (ret, Ek::Method(m, Box::new(b), out))
                }
            }
            Expr::Lambda(..) => {
                return Err((line, "a rule like item => ... is given to a list method: filter, map, sortBy, any, all, count or sum".into()))
            }
        };
        Ok(Ex { ty, line, kind })
    }

    fn args(&mut self, name: &str, args: &[Expr], params: &[Type], scope: &mut Scope, line: usize) -> TResult<Vec<Ex>> {
        if args.len() != params.len() {
            return Err((line, format!("{} expects {} argument(s), found {}", name, params.len(), args.len())));
        }
        let mut out = Vec::new();
        for (i, (a, want)) in args.iter().zip(params).enumerate() {
            let x = self.expr(a, scope)?;
            if !want.fits(&x.ty) {
                return Err((
                    a.line(),
                    format!("argument {} of {} expects {}, found {}", i + 1, name, want.name(), x.ty.name()),
                ));
            }
            out.push(x);
        }
        Ok(out)
    }
}

fn bin_type(op: BinOp, l: &Type, r: &Type) -> Result<Type, String> {
    use BinOp::*;
    let unknown = *l == Type::Unknown || *r == Type::Unknown;
    let both = |t: Type| *l == t && *r == t;
    let numeric = both(Type::Int) || both(Type::Float);
    match op {
        Add | Sub | Mul | Div | Mod => {
            if unknown {
                return Ok(Type::Unknown);
            }
            if numeric || (op == Add && both(Type::Str)) {
                return Ok(l.clone());
            }
            let verb = match op {
                Add => "add",
                Sub => "subtract",
                Mul => "multiply",
                Div => "divide",
                _ => "take the remainder of",
            };
            let hint = match (l, r) {
                (Type::Int, Type::Float) | (Type::Float, Type::Int) => ". Convert the Int with .toFloat()",
                (Type::Str, _) | (_, Type::Str) if op == Add => ". To build text, write \"{value}\"",
                (Type::List(_), _) if op == Add => ". To extend a list, use .add(item)",
                _ => "",
            };
            Err(format!(
                "cannot {} {} and {}. BOLD is strictly typed and does not convert implicitly{}",
                verb,
                l.name(),
                r.name(),
                hint
            ))
        }
        Lt | Gt | Le | Ge => {
            if unknown || numeric {
                Ok(Type::Bool)
            } else {
                Err(format!("comparison requires two Ints or two Floats, found {} and {}", l.name(), r.name()))
            }
        }
        Eq | Ne => {
            if l.fits(r) && *l != Type::Unit {
                Ok(Type::Bool)
            } else {
                Err(format!("cannot compare {} with {}", l.name(), r.name()))
            }
        }
        And | Or => {
            if Type::Bool.fits(l) && Type::Bool.fits(r) {
                Ok(Type::Bool)
            } else {
                Err("&& and || require Bool operands".into())
            }
        }
    }
}

/// The methods every built-in type has.
fn method(ty: &Type, name: &str) -> Result<(Method, Vec<Type>, Type), String> {
    use Type::*;
    let (list, names): (Option<(Method, Vec<Type>, Type)>, &[&str]) = match ty {
        Str => (
            match name {
                "length" => Some((Method::StrLen, vec![], Int)),
                "upper" => Some((Method::Upper, vec![], Str)),
                "lower" => Some((Method::Lower, vec![], Str)),
                "trim" => Some((Method::Trim, vec![], Str)),
                "contains" => Some((Method::StrContains, vec![Str], Bool)),
                "split" => Some((Method::Split, vec![Str], List(Box::new(Str)))),
                "toInt" => Some((Method::StrToInt, vec![Int], Int)),
                "toFloat" => Some((Method::StrToFloat, vec![Float], Float)),
                "encoded" => Some((Method::Encoded, vec![], Str)),
                _ => None,
            },
            &["length", "upper", "lower", "trim", "contains", "split", "toInt", "toFloat", "encoded"],
        ),
        Int => (
            match name {
                "toFloat" => Some((Method::IntToFloat, vec![], Float)),
                _ => None,
            },
            &["toFloat"],
        ),
        Float => (
            match name {
                "toInt" => Some((Method::FloatToInt, vec![], Int)),
                "format" => Some((Method::Format, vec![Int], Str)),
                _ => None,
            },
            &["toInt", "format"],
        ),
        List(t) => (
            match name {
                "length" => Some((Method::ListLen, vec![], Int)),
                "add" => Some((Method::Add, vec![(**t).clone()], ty.clone())),
                "removeAt" => Some((Method::RemoveAt, vec![Int], ty.clone())),
                "reversed" => Some((Method::Reversed, vec![], ty.clone())),
                "take" => Some((Method::Take, vec![Int], ty.clone())),
                "contains" => Some((Method::ListContains, vec![(**t).clone()], Bool)),
                "join" if t.fits(&Str) => Some((Method::Join, vec![Str], Str)),
                _ => None,
            },
            &["length", "add", "removeAt", "contains", "join", "reversed", "take", "filter", "map", "sortBy", "any", "all", "count", "sum"],
        ),
        _ => (None, &[]),
    };
    list.ok_or_else(|| match names {
        [] => format!("{} has no methods. Write a fn that takes it", ty.name()),
        _ => format!("{} has no method named {}. It has: {}", ty.name(), name, names.join(", ")),
    })
}

/// ". Did you mean X?" when something close exists.
pub fn suggest<'a>(name: &str, options: impl Iterator<Item = &'a str>) -> String {
    let limit = if name.chars().count() <= 3 { 1 } else { 2 };
    let mut best: Option<(usize, &str)> = None;
    for o in options {
        let d = distance(name, o);
        if d <= limit && best.map_or(true, |b| (d, o) < b) {
            best = Some((d, o));
        }
    }
    best.map_or(String::new(), |(_, o)| format!(". Did you mean {}?", o))
}

fn distance(a: &str, b: &str) -> usize {
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cost = if ca == *cb { prev } else { 1 + prev.min(row[j]).min(row[j + 1]) };
            prev = row[j + 1];
            row[j + 1] = cost;
        }
    }
    row[b.len()]
}
