// The JavaScript backend: turns checked BOLD code into plain JavaScript.
//
// The output is ordinary code with no framework underneath it. Results match
// the bld virtual machine, including error messages, with one difference that
// browsers impose: an Int is exact up to 2^53 and going past that is reported
// as an error instead of silently losing digits.

use crate::ir::{Ek, Ex, Fun, Host, Method, Piece, Program, Query, St, Step, Var};
use crate::parser::{BinOp, Type};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt::Write;

/// Small helpers, included only when a program uses them.
const HELPERS: &[(&str, &str, &[&str])] = &[
    ("$e", "const $e=(l,m)=>{throw new Error(`BOLD runtime error [line ${l}] ${m}`)};", &[]),
    ("$i", "const $i=(n,l)=>Number.isSafeInteger(n)?n:$e(l,\"this number is too large for an Int in the browser\");", &["$e"]),
    ("$div", "const $div=(a,b,l)=>b===0?$e(l,\"division by zero\"):Math.trunc(a/b);", &["$e"]),
    ("$mod", "const $mod=(a,b,l)=>b===0?$e(l,\"modulo by zero\"):a%b;", &["$e"]),
    ("$out", "const $out=(i,n)=>`there is no item ${i}: the list `+(n===0?\"is empty\":n===1?\"has 1 item, numbered 0\":`has ${n} items, numbered 0 to ${n-1}`);", &[]),
    ("$at", "const $at=(a,i,l)=>i>=0&&i<a.length?a[i]:$e(l,$out(i,a.length));", &["$e", "$out"]),
    ("$ix", "const $ix=(a,i,l)=>i>=0&&i<a.length?i:$e(l,$out(i,a.length));", &["$e", "$out"]),
    ("$rm", "const $rm=(a,i,l)=>{$ix(a,i,l);const b=a.slice();b.splice(i,1);return b};", &["$ix"]),
    ("$set", "const $set=(c,p,v,l,k=0)=>{if(k===p.length)return v;const q=p[k];if(Array.isArray(c)){$ix(c,q,l);const b=c.slice();b[q]=$set(c[q],p,v,l,k+1);return b}return{...c,[q]:$set(c[q],p,v,l,k+1)}};", &["$ix"]),
    ("$eq", "const $eq=(a,b)=>{if(a===b)return true;if(typeof a!==\"object\"||typeof b!==\"object\")return false;if(Array.isArray(a))return a.length===b.length&&a.every((x,i)=>$eq(x,b[i]));for(const k in a)if(!$eq(a[k],b[k]))return false;return true};", &[]),
    ("$big", "const $big=s=>{const m=/^(-?)(\\d+)(?:\\.(\\d+))?e([+-]\\d+)$/.exec(s);if(!m)return s;const d=m[2]+(m[3]||\"\"),p=m[2].length+ +m[4];return m[1]+(p<=0?\"0.\"+\"0\".repeat(-p)+d:p>=d.length?d+\"0\".repeat(p-d.length):d.slice(0,p)+\".\"+d.slice(p))};", &[]),
    ("$f", "const $f=n=>Number.isInteger(n)&&Math.abs(n)<1e15?(Object.is(n,-0)?\"-0.0\":n+\".0\"):n===Infinity?\"inf\":n===-Infinity?\"-inf\":$big(String(n));", &["$big"]),
    ("$fmt", "const $fmt=(n,p,l)=>p<0||p>20?$e(l,\"format takes 0 to 20 decimal places\"):!Number.isFinite(n)||Math.abs(n)>=1e21?$f(n):n.toFixed(p);", &["$e", "$f"]),
    ("$toi", "const $toi=(s,d)=>{s=s.trim();if(!/^[+-]?\\d+$/.test(s))return d;const n=Number(s);return Number.isSafeInteger(n)?n:d};", &[]),
    ("$tof", "const $tof=(s,d)=>{s=s.trim();return/^[+-]?\\d+(\\.\\d+)?$/.test(s)?Number(s):d};", &[]),
    ("$trunc", "const $trunc=(n,l)=>{n=Math.trunc(n);return Number.isSafeInteger(n)?n:$e(l,\"this number is too large for an Int\")};", &["$e"]),
    ("$date", "const $date=n=>n>0?new Date(n).toLocaleDateString(undefined,{day:\"numeric\",month:\"short\",year:\"numeric\"}):\"\";", &[]),
    ("$time", "const $time=n=>n>0?new Date(n).toLocaleTimeString(undefined,{hour:\"numeric\",minute:\"2-digit\"}):\"\";", &[]),
    ("$ago", "const $ago=(t,n)=>{const m=Math.floor((n-t)/6e4),h=Math.floor(m/60),d=Math.floor(h/24);return t<=0?\"\":m<1?\"just now\":m<60?m+\" min ago\":h<24?h+\" h ago\":d<7?d+(d===1?\" day ago\":\" days ago\"):$date(t)};", &["$date"]),
    ("$split", "const $split=(s,p)=>p===\"\"?[...s]:s.split(p);", &[]),
    ("$enc", "const $enc=s=>{try{return encodeURIComponent(s)}catch{return encodeURIComponent(s.replace(/[\\ud800-\\udfff]/g,\"\\ufffd\"))}};", &[]),
    ("$hue", "const $hue=s=>{let h=7;s=s.trim();for(let i=0;i<s.length;i++)h=(h*31+s.charCodeAt(i))%9973;return 130+h*137%280};", &[]),
    ("$ini", "const $ini=s=>s.trim().split(/\\s+/).slice(0,2).map(w=>[...w][0]||\"\").join(\"\").toUpperCase();", &[]),
    ("$sort", "const $sort=(a,k)=>a.map((v,i)=>[k(v),i,v]).sort((x,y)=>{const p=x[0],q=y[0];return p<q?-1:p>q?1:p!==p?(q!==q?x[1]-y[1]:1):q!==q?-1:x[1]-y[1]}).map(t=>t[2]);", &[]),
    ("$url", "const $url=u=>/^(https?:|mailto:|tel:|data:image\\/|[^:]*([/?#]|$))/i.test(u)?u:\"#\";", &[]),
];

pub struct Js<'a> {
    p: &'a Program,
    /// JavaScript names for app state and derived values.
    globals: Vec<String>,
    /// State that is changed in place somewhere (see `owned`).
    owned_globals: HashSet<usize>,
    /// Which globals are derived values.
    derived: HashSet<usize>,
    /// True while writing code that changes state. A derived value read there
    /// is brought up to date first, so an action never sees a stale one.
    acting: Cell<bool>,
    helpers: RefCell<BTreeSet<&'static str>>,
    printers: RefCell<BTreeSet<usize>>,
    /// Types of answers that sends expect, each checked on arrival.
    answers: RefCell<Vec<Type>>,
    counter: Cell<usize>,
}

/// Names for the locals of one function.
pub struct Names {
    names: Vec<String>,
    owned: HashSet<usize>,
}

impl Names {
    pub fn get(&self, i: usize) -> &str {
        &self.names[i]
    }
}

impl<'a> Js<'a> {
    pub fn new(p: &'a Program, globals: Vec<String>, derived: HashSet<usize>, extra: &[&St]) -> Js<'a> {
        let mut owned = HashSet::new();
        for f in &p.actions {
            owned_in(&f.body, &mut |v| {
                if let Var::Global(g) = v {
                    owned.insert(g);
                }
            });
        }
        for s in extra {
            owned_in(std::slice::from_ref(*s), &mut |v| {
                if let Var::Global(g) = v {
                    owned.insert(g);
                }
            });
        }
        Js {
            p,
            globals,
            owned_globals: owned,
            derived,
            acting: Cell::new(false),
            helpers: RefCell::new(BTreeSet::new()),
            printers: RefCell::new(BTreeSet::new()),
            answers: RefCell::new(Vec::new()),
            counter: Cell::new(0),
        }
    }

    pub fn names(&self, locals: &[(String, Type)], body: &[St]) -> Names {
        let mut seen: HashMap<&str, usize> = HashMap::new();
        let names = locals
            .iter()
            .map(|(n, _)| {
                let k = seen.entry(n).or_insert(0);
                *k += 1;
                if *k == 1 {
                    ident("_", n)
                } else {
                    format!("{}${}", ident("_", n), k)
                }
            })
            .collect();
        let mut owned = HashSet::new();
        owned_in(body, &mut |v| {
            if let Var::Local(i) = v {
                owned.insert(i);
            }
        });
        Names { names, owned }
    }

    pub fn need(&self, name: &'static str) -> &'static str {
        let (n, _, deps) = HELPERS.iter().find(|h| h.0 == name).expect("helper exists");
        if self.helpers.borrow_mut().insert(n) {
            for d in *deps {
                self.need(d);
            }
        }
        name
    }

    fn fresh(&self) -> usize {
        self.counter.set(self.counter.get() + 1);
        self.counter.get()
    }

    /// Every fn and action, as JavaScript functions.
    pub fn functions(&self) -> String {
        let mut out = String::new();
        for f in &self.p.fns {
            self.function("f_", f, &mut out);
        }
        self.acting.set(true);
        for f in &self.p.actions {
            self.function("a_", f, &mut out);
        }
        self.acting.set(false);
        out
    }

    /// Code for an event handler, which may change state.
    pub fn handler(&self, st: &St, n: &Names) -> String {
        self.acting.set(true);
        let code = self.stmt(st, n);
        self.acting.set(false);
        code
    }

    fn function(&self, prefix: &str, f: &Fun, out: &mut String) {
        let names = self.names(&f.locals, &f.body);
        let params: Vec<&str> = (0..f.params).map(|i| names.get(i)).collect();
        let _ = writeln!(out, "function {}({}){{{}}}", ident(prefix, &f.name), params.join(","), self.block(&f.body, &names));
    }

    /// Helper definitions for everything emitted so far.
    pub fn prelude(&self) -> String {
        let mut out = String::new();
        let mut done = BTreeSet::new();
        loop {
            let next = self.printers.borrow().iter().find(|i| !done.contains(*i)).copied();
            let Some(id) = next else { break };
            done.insert(id);
            let s = &self.p.structs[id];
            let mut fields: Vec<&(String, Type)> = s.fields.iter().collect();
            fields.sort_by(|a, b| a.0.cmp(&b.0));
            let parts: Vec<String> = fields
                .iter()
                .map(|(n, t)| format!("{}+{}", quote(&format!("{}: ", n)), self.shown(&format!("x{}", member(n)), t)))
                .collect();
            let _ = writeln!(
                out,
                "const {}=x=>{}+{}+\" }}\";",
                ident("p_", &s.name),
                quote(&format!("{} {{ ", s.name)),
                if parts.is_empty() { "\"\"".into() } else { parts.join("+\", \"+") }
            );
        }
        let mut head = String::new();
        for (name, code, _) in HELPERS {
            if self.helpers.borrow().contains(name) {
                head.push_str(code);
                head.push('\n');
            }
        }
        head + &out
    }

    pub fn block(&self, body: &[St], n: &Names) -> String {
        body.iter().map(|s| self.stmt(s, n)).collect::<Vec<_>>().join("")
    }

    /// Lists a variable may change in place carry a flag beside them: 1 means
    /// nothing else holds this list, so it can grow without being copied.
    fn flag(&self, v: Var, n: &Names) -> Option<String> {
        match v {
            Var::Local(i) if n.owned.contains(&i) => Some(format!("$o{}", n.names[i])),
            Var::Global(i) if self.owned_globals.contains(&i) => Some(format!("$o{}", self.globals[i])),
            _ => None,
        }
    }

    fn var<'n>(&'n self, v: Var, n: &'n Names) -> &'n str {
        match v {
            Var::Local(i) => &n.names[i],
            Var::Global(i) => &self.globals[i],
        }
    }

    /// The answer types sends expect. Number k is checked by `$rv{k}`.
    pub fn answers(&self) -> Vec<Type> {
        self.answers.borrow().clone()
    }

    /// Code to run after a state is replaced from outside an action.
    pub fn unshare(&self, g: usize) -> String {
        if self.owned_globals.contains(&g) { format!("$o{}=0;", self.globals[g]) } else { String::new() }
    }

    pub fn global_flags(&self) -> Vec<String> {
        let mut ids: Vec<&usize> = self.owned_globals.iter().collect();
        ids.sort();
        ids.iter().map(|i| format!("$o{}=0", self.globals[**i])).collect()
    }

    fn stmt(&self, s: &St, n: &Names) -> String {
        match s {
            St::Let(i, e) => {
                let v = self.value(e, n);
                match self.flag(Var::Local(*i), n) {
                    Some(f) => format!("let {}={},{}={};", n.names[*i], v, f, fresh_list(e) as u8),
                    None => format!("let {}={};", n.names[*i], v),
                }
            }
            St::Set(var, path, e, line) => {
                let set = self.set(*var, path, e, *line, n);
                match var {
                    Var::Global(g) => format!("{}{}", set, mark(*g)),
                    Var::Local(_) => set,
                }
            }
            St::If(branches, els) => {
                let mut out = String::new();
                for (i, (c, b)) in branches.iter().enumerate() {
                    if i > 0 {
                        out.push_str("else ");
                    }
                    let _ = write!(out, "if({}){{{}}}", self.value(c, n), self.block(b, n));
                }
                if let Some(b) = els {
                    let _ = write!(out, "else{{{}}}", self.block(b, n));
                }
                out
            }
            St::Range(i, a, b, body) => {
                let k = self.fresh();
                let v = &n.names[*i];
                format!(
                    "for(let {v}={},$e{k}={};{v}<$e{k};{v}++){{{}}}",
                    self.value(a, n),
                    self.value(b, n),
                    self.block(body, n)
                )
            }
            St::Each(v, i, list, body) => {
                let k = self.fresh();
                let index = i.map_or(String::new(), |i| format!("const {}=$n{k};", n.names[i]));
                format!(
                    "{{const $l{k}={};for(let $n{k}=0;$n{k}<$l{k}.length;$n{k}++){{const {}=$l{k}[$n{k}];{index}{}}}}}",
                    self.value(list, n),
                    n.names[*v],
                    self.block(body, n)
                )
            }
            St::While(c, b) => format!("while({}){{{}}}", self.value(c, n), self.block(b, n)),
            St::Return(None) => "return;".into(),
            St::Return(Some(e)) => format!("return {};", self.value(e, n)),
            St::Expr(e) => format!("{};", self.value(e, n)),
            St::Goto(None) => "$go.back();".into(),
            St::Goto(Some(e)) => format!("location.hash={};", self.value(e, n)),
            St::Toast(text, None) => format!("$toast({});", self.value(text, n)),
            St::Toast(text, Some((label, run))) => {
                let Ek::Action(i, args) = &run.kind else { unreachable!("checked") };
                // What the button works on is settled now, not when it is pressed.
                let names: Vec<String> = (0..args.len()).map(|k| format!("$t{k}")).collect();
                let names = names.join(",");
                let given: Vec<String> = args.iter().map(|a| self.value(a, n)).collect();
                format!(
                    "$toast({},{},(({names})=>()=>{{try{{{}({names})}}finally{{$F()}}}})({}));",
                    self.value(text, n),
                    self.value(label, n),
                    ident("a_", &self.p.actions[*i].name),
                    given.join(",")
                )
            }
            St::More(g) => format!("$h{g}.more();"),
            St::Write(s) => {
                let action = |i: usize| ident("a_", &self.p.actions[i].name);
                format!(
                    "$write({},\"{}\",{},{},{});",
                    s.collection,
                    match s.kind {
                        crate::parser::Write::Add => "add",
                        crate::parser::Write::Change => "change",
                        crate::parser::Write::Remove => "remove",
                    },
                    self.value(&s.item, n),
                    match s.then {
                        None => "null".into(),
                        Some((i, true)) => action(i),
                        Some((i, false)) => format!("()=>{}()", action(i)),
                    },
                    s.els.map_or("null".into(), action)
                )
            }
            St::Send(s) => {
                let body = s.body.as_ref().map_or("undefined".to_string(), |b| self.value(b, n));
                let action = |i: usize| ident("a_", &self.p.actions[i].name);
                let check = match &s.then {
                    Some((_, Some(ty))) => {
                        let mut all = self.answers.borrow_mut();
                        let k = all.iter().position(|t| t == ty).unwrap_or_else(|| {
                            all.push(ty.clone());
                            all.len() - 1
                        });
                        format!("$rv{k}")
                    }
                    _ => "null".into(),
                };
                format!(
                    "$send({},{},{},{},{},{});",
                    quote(s.method),
                    self.value(&s.url, n),
                    body,
                    check,
                    s.then.as_ref().map_or("null".into(), |t| action(t.0)),
                    s.els.map_or("null".into(), action)
                )
            }
        }
    }

    fn set(&self, var: Var, path: &[Step], e: &Ex, line: usize, n: &Names) -> String {
        let name = self.var(var, n);
        let flag = self.flag(var, n);
        let own = |f: &str| format!("if(!{f}){{{name}={name}.slice();{f}=1}}");
        match (path.split_first(), &flag) {
            (None, Some(f)) => {
                if let Ek::Method(Method::Add, base, args) = &e.kind {
                    if matches!(base.kind, Ek::Var(v) if v == var) {
                        return format!("{{const $v={};{}{name}.push($v)}}", self.value(&args[0], n), own(f));
                    }
                }
                format!("{name}={};{f}={};", self.value(e, n), fresh_list(e) as u8)
            }
            (None, None) => format!("{name}={};", self.value(e, n)),
            (Some((Step::Index(i), rest)), Some(f)) => {
                let i = self.value(i, n);
                let steps = self.path(rest, n);
                let v = self.value(e, n);
                let ix = self.need("$ix");
                let inner = match rest {
                    [] => "$v".into(),
                    [Step::Field(_, f)] => format!("{{...{name}[$k],{}:$v}}", key(f)),
                    _ => format!("{}({name}[$k],$p,$v,{line})", self.need("$set")),
                };
                let p = if matches!(rest, [] | [Step::Field(..)]) { String::new() } else { format!(",$p={steps}") };
                format!("{{const $k={i}{p},$v={v};{ix}({name},$k,{line});{}{name}[$k]={inner}}}", own(f))
            }
            (Some((Step::Field(_, f), [])), _) => {
                format!("{{const $v={};{name}={{...{name},{}:$v}}}}", self.value(e, n), key(f))
            }
            (Some(_), _) => {
                format!("{name}={}({name},{},{},{line});", self.need("$set"), self.path(path, n), self.value(e, n))
            }
        }
    }

    fn path(&self, steps: &[Step], n: &Names) -> String {
        let parts: Vec<String> = steps
            .iter()
            .map(|s| match s {
                Step::Field(_, f) => quote(f),
                Step::Index(i) => self.value(i, n),
            })
            .collect();
        format!("[{}]", parts.join(","))
    }

    /// A value that something else may now hold on to.
    pub fn value(&self, e: &Ex, n: &Names) -> String {
        if let Ek::Var(v) = e.kind {
            if let Some(f) = self.flag(v, n) {
                return format!("({}=0,{})", f, self.var(v, n));
            }
        }
        self.look(e, n)
    }

    /// A value that is only read on the spot.
    pub fn look(&self, e: &Ex, n: &Names) -> String {
        let line = e.line;
        let v = |e: &Ex| self.value(e, n);
        let r = |e: &Ex| self.look(e, n);
        match &e.kind {
            Ek::Int(k) if k.unsigned_abs() > (1 << 53) - 1 => format!("{}({},{})", self.need("$i"), k, line),
            // Parentheses keep a - -5 from turning into a-- 5.
            Ek::Int(k) if *k < 0 => format!("({})", k),
            Ek::Int(k) => k.to_string(),
            Ek::Float(f) if f.is_infinite() => "Infinity".into(),
            Ek::Float(f) if f.is_sign_negative() => format!("({:?})", f),
            Ek::Float(f) => format!("{:?}", f),
            Ek::Str(s) => quote(s),
            Ek::Bool(b) => b.to_string(),
            Ek::Var(Var::Global(g)) if self.acting.get() && self.derived.contains(g) => {
                format!("($D(),{})", self.globals[*g])
            }
            Ek::Var(x) => self.var(*x, n).to_string(),
            Ek::Neg(x) => format!("(-{})", v(x)),
            Ek::Not(x) => format!("!{}", v(x)),
            Ek::Bin(op, a, b) => self.binary(*op, a, b, line, n),
            Ek::Call(f, args) => self.call("f_", &self.p.fns[*f].name, args, n),
            Ek::Action(f, args) => self.call("a_", &self.p.actions[*f].name, args, n),
            Ek::Print(x) if x.ty == Type::Unit => format!("({},console.log(\"()\"))", v(x)),
            Ek::Print(x) => format!("console.log({})", self.shown(&r(x), &x.ty)),
            Ek::Field(b, i) => {
                let Type::Struct(s) = &b.ty else { unreachable!("checked") };
                let def = self.p.structs.iter().find(|d| d.name == *s).expect("checked");
                format!("{}{}", r(b), member(&def.fields[*i].0))
            }
            Ek::Struct(id, fields) => {
                let def = &self.p.structs[*id].fields;
                let parts: Vec<String> = fields.iter().map(|(i, x)| format!("{}:{}", key(&def[*i].0), v(x))).collect();
                format!("({{{}}})", parts.join(","))
            }
            Ek::List(items) => format!("[{}]", items.iter().map(v).collect::<Vec<_>>().join(",")),
            Ek::Index(b, i) => format!("{}({},{},{})", self.need("$at"), r(b), v(i), line),
            Ek::Method(m, b, args) => self.method(*m, b, args, line, n),
            Ek::Query(q, list, item, rule) => {
                let (l, x, f) = (r(list), n.get(*item), v(rule));
                match q {
                    Query::Filter => format!("{l}.filter({x}=>{f})"),
                    Query::Map => format!("{l}.map({x}=>{f})"),
                    Query::SortBy => format!("{}({l},{x}=>{f})", self.need("$sort")),
                    Query::Any => format!("{l}.some({x}=>{f})"),
                    Query::All => format!("{l}.every({x}=>{f})"),
                    Query::Count => format!("{l}.reduce(($s,{x})=>$s+({f}?1:0),0)"),
                    Query::Sum if rule.ty == Type::Float => format!("{l}.reduce(($s,{x})=>$s+{f},0)"),
                    Query::Sum => format!("{l}.reduce(($s,{x})=>{}($s+{f},{line}),0)", self.need("$i")),
                }
            }
            Ek::Template(pieces) => self.template(pieces, n),
            Ek::Incoming => "$in".into(),
            Ek::Host(host, args) => {
                let args: Vec<String> = args.iter().map(v).collect();
                let name = match host {
                    Host::Now => "Date.now",
                    Host::Date => self.need("$date"),
                    Host::Time => self.need("$time"),
                    Host::Ago => self.need("$ago"),
                    Host::SignIn => "$account.in",
                    Host::SignUp => "$account.up",
                    Host::SignOut => "$account.out",
                    Host::ResetPassword => "$account.reset",
                    Host::EnterCode => "$account.code",
                    Host::NewPassword => "$account.fresh",
                    Host::ChangePassword => "$account.change",
                    Host::Rename => "$account.rename",
                    Host::One => "$account.one",
                    Host::Install => "$install",
                };
                format!("{}({})", name, args.join(","))
            }
        }
    }

    fn call(&self, prefix: &str, name: &str, args: &[Ex], n: &Names) -> String {
        let args: Vec<String> = args.iter().map(|a| self.value(a, n)).collect();
        format!("{}({})", ident(prefix, name), args.join(","))
    }

    fn binary(&self, op: BinOp, a: &Ex, b: &Ex, line: usize, n: &Names) -> String {
        use BinOp::*;
        let (x, y) = (self.look(a, n), self.look(b, n));
        let int = a.ty == Type::Int;
        let sign = match op {
            Add => "+",
            Sub => "-",
            Mul => "*",
            Div => "/",
            Mod => "%",
            Lt => "<",
            Gt => ">",
            Le => "<=",
            Ge => ">=",
            And => "&&",
            Or => "||",
            Eq | Ne if matches!(a.ty, Type::List(_) | Type::Struct(_)) => {
                let not = if op == Ne { "!" } else { "" };
                return format!("{}{}({},{})", not, self.need("$eq"), x, y);
            }
            Eq => "===",
            Ne => "!==",
        };
        match op {
            Add | Sub | Mul if int => format!("{}({}{}{},{})", self.need("$i"), x, sign, y, line),
            Div if int => format!("{}({},{},{})", self.need("$div"), x, y, line),
            Mod if int => format!("{}({},{},{})", self.need("$mod"), x, y, line),
            _ => format!("({}{}{})", x, sign, y),
        }
    }

    fn method(&self, m: Method, b: &Ex, args: &[Ex], line: usize, n: &Names) -> String {
        let s = self.look(b, n);
        let a = args.first().map(|a| self.value(a, n)).unwrap_or_default();
        match m {
            Method::StrLen => format!("[...{}].length", s),
            Method::Upper => format!("{}.toUpperCase()", s),
            Method::Lower => format!("{}.toLowerCase()", s),
            Method::Trim => format!("{}.trim()", s),
            Method::StrContains => format!("{}.includes({})", s, a),
            Method::Split => format!("{}({},{})", self.need("$split"), s, a),
            Method::Encoded => format!("{}({})", self.need("$enc"), s),
            Method::StrToInt => format!("{}({},{})", self.need("$toi"), s, a),
            Method::StrToFloat => format!("{}({},{})", self.need("$tof"), s, a),
            // + 0 turns the -0 that JavaScript can produce back into 0.
            Method::IntToFloat => format!("({}+0)", s),
            Method::FloatToInt => format!("{}({},{})", self.need("$trunc"), s, line),
            Method::Format => format!("{}({},{},{})", self.need("$fmt"), s, a, line),
            Method::ListLen => format!("{}.length", s),
            Method::Add => format!("{}.concat([{}])", s, a),
            Method::RemoveAt => format!("{}({},{},{})", self.need("$rm"), s, a, line),
            Method::Reversed => format!("{}.slice().reverse()", s),
            Method::Take => format!("{}.slice(0,Math.max(0,{}))", s, a),
            Method::ListContains => match args[0].ty {
                Type::List(_) | Type::Struct(_) => format!("{}.some(x=>{}(x,{}))", s, self.need("$eq"), a),
                _ => format!("({}.indexOf({})>=0)", s, a),
            },
            Method::Join => format!("{}.join({})", s, a),
        }
    }

    fn template(&self, pieces: &[Piece], n: &Names) -> String {
        if let [Piece::Value(x)] = pieces {
            if x.ty == Type::Str {
                return self.look(x, n);
            }
        }
        let mut out = String::from("`");
        for p in pieces {
            match p {
                Piece::Text(t) => out.push_str(&escape(t).replace('`', "\\`").replace('$', "\\$")),
                Piece::Value(x) => {
                    let v = self.look(x, n);
                    let _ = write!(out, "${{{}}}", if x.ty == Type::Float { self.shown(&v, &x.ty) } else { v });
                }
            }
        }
        out.push('`');
        out
    }

    /// How system.print and text show a value.
    fn shown(&self, v: &str, ty: &Type) -> String {
        match ty {
            Type::Str => v.to_string(),
            Type::Float => format!("{}({})", self.need("$f"), v),
            Type::List(t) => format!("\"[\"+{}.map(v=>{}).join(\", \")+\"]\"", v, self.shown("v", t)),
            Type::Struct(s) => {
                let id = self.p.structs.iter().position(|d| d.name == *s).expect("checked");
                self.printers.borrow_mut().insert(id);
                format!("{}({})", ident("p_", s), v)
            }
            _ => format!("String({})", v),
        }
    }
}

/// Record that a piece of app state changed.
pub fn mark(g: usize) -> String {
    format!("$d{}|={};", g / 30, 1u32 << (g % 30))
}

/// A complete script for a core-language program.
pub fn program(p: &Program) -> String {
    let js = Js::new(p, Vec::new(), HashSet::new(), &[]);
    let body = js.functions();
    format!("\"use strict\";\n{}{}f_main();\n", js.prelude(), body)
}

/// Does this expression build a new list that nobody else holds?
fn fresh_list(e: &Ex) -> bool {
    matches!(
        e.kind,
        Ek::List(_)
            | Ek::Method(Method::Add | Method::RemoveAt | Method::Split | Method::Reversed | Method::Take, ..)
            | Ek::Query(Query::Filter | Query::Map | Query::SortBy, ..)
    )
}

/// Report every list that is extended or edited in place.
fn owned_in(body: &[St], found: &mut dyn FnMut(Var)) {
    for s in body {
        match s {
            St::Set(v, path, e, _) => match path.first() {
                None => {
                    if let Ek::Method(Method::Add, base, _) = &e.kind {
                        if matches!(base.kind, Ek::Var(b) if b == *v) {
                            found(*v);
                        }
                    }
                }
                Some(Step::Index(_)) => found(*v),
                Some(Step::Field(..)) => {}
            },
            St::If(branches, els) => {
                for (_, b) in branches {
                    owned_in(b, found);
                }
                if let Some(b) = els {
                    owned_in(b, found);
                }
            }
            St::Range(_, _, _, b) | St::Each(_, _, _, b) | St::While(_, b) => owned_in(b, found),
            _ => {}
        }
    }
}

/// A JavaScript identifier for a BOLD name. The prefix keeps it clear of
/// JavaScript's own words.
pub fn ident(prefix: &str, name: &str) -> String {
    let mut s = String::from(prefix);
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            s.push(c);
        } else {
            let _ = write!(s, "$u{:x}", c as u32);
        }
    }
    s
}

fn plain(name: &str) -> bool {
    name != "__proto__" && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

pub fn key(name: &str) -> String {
    if plain(name) {
        name.to_string()
    } else {
        format!("[{}]", quote(name))
    }
}

fn member(name: &str) -> String {
    if plain(name) {
        format!(".{}", name)
    } else {
        format!("[{}]", quote(name))
    }
}

/// Escape text for a JavaScript string that may sit inside a <script> tag.
fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '<' => out.push_str("\\x3c"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            '\0' => out.push_str("\\x00"),
            c => out.push(c),
        }
    }
    out
}

pub fn quote(s: &str) -> String {
    format!("\"{}\"", escape(s).replace('"', "\\\""))
}
