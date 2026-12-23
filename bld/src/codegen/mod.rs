// BOLD code generation. Phase 4 of the bld compiler pipeline.
//
// Two backends read the same checked program (ir.rs):
//   this file + vm.rs   compact register bytecode, run by bld
//   js.rs               JavaScript, for the logic inside BOLD apps
//
// Types are already proven, so every arithmetic instruction is specialised
// (AddI, AddF, ...) and nothing is looked up by name while a program runs.

pub mod js;
pub mod vm;

use crate::ir::{Ek, Ex, Fun, Method, Piece, Program, Query, St, Step, Var};
use crate::parser::{BinOp, Type};
use std::rc::Rc;
use vm::Value;

type R = u16;

#[derive(Clone, Copy, Debug)]
pub enum Op {
    Mov(R, R),
    Int(R, i32),
    Const(R, u32),
    AddI(R, R, R),
    SubI(R, R, R),
    MulI(R, R, R),
    DivI(R, R, R),
    ModI(R, R, R),
    AddIK(R, R, i16),
    AddF(R, R, R),
    SubF(R, R, R),
    MulF(R, R, R),
    DivF(R, R, R),
    ModF(R, R, R),
    NegI(R, R),
    NegF(R, R),
    Not(R, R),
    Concat(R, R, R),
    /// Append to the text in the first register in place.
    Append(R, R),
    LtI(R, R, R),
    LeI(R, R, R),
    LtF(R, R, R),
    LeF(R, R, R),
    Eq(R, R, R),
    Jump(u32),
    IfFalse(R, u32),
    IfTrue(R, u32),
    // Compare two Ints and jump in one step.
    JLt(R, R, u32),
    JLe(R, R, u32),
    JEq(R, R, u32),
    JNe(R, R, u32),
    JLtK(R, i16, u32),
    JLeK(R, i16, u32),
    JGtK(R, i16, u32),
    JGeK(R, i16, u32),
    JEqK(R, i16, u32),
    JNeK(R, i16, u32),
    /// Counter += 1, jump back while it is below the end.
    Loop(R, R, u32),
    /// Registers: list, position. Sets the item or leaves the loop.
    Next(R, R, u32),
    /// Arguments start at the first register, and the result lands there.
    Call(R, u32),
    Return(R),
    ReturnUnit,
    Print(R),
    Field(R, R, R),
    /// Destination, first field register, struct id.
    Struct(R, R, u32),
    /// Destination, first item register, count.
    List(R, R, u32),
    Index(R, R, R),
    Len(R, R),
    Push(R, R),
    /// Target variable, first register (steps, then value), path id.
    Store(R, R, u32),
    /// Destination, list, keys: the list ordered by its keys, ties in order.
    SortBy(R, R, R),
    /// Destination, first register (receiver, then arguments), method.
    Method(R, R, Method),
    /// Destination, first piece register, count.
    Text(R, R, u32),
}

/// Where a Store goes: a field number, or the register holding an index.
#[derive(Clone, Copy, Debug)]
pub enum Hop {
    Field(usize),
    Index(R),
}

pub struct Code {
    pub name: String,
    pub ops: Vec<Op>,
    pub lines: Vec<u32>,
    pub regs: usize,
    /// Registers that can hold text, lists or structs, released on return.
    pub heap: Vec<R>,
}

pub struct Module {
    pub fns: Vec<Code>,
    pub consts: Vec<Value>,
    pub paths: Vec<Vec<Hop>>,
    pub structs: Vec<(String, Vec<String>)>,
    pub main: usize,
}

type CResult<T> = Result<T, (usize, String)>;

pub fn compile(p: &Program) -> CResult<Module> {
    let mut m = Module {
        fns: Vec::new(),
        consts: Vec::new(),
        paths: Vec::new(),
        structs: p
            .structs
            .iter()
            .map(|s| (s.name.clone(), s.fields.iter().map(|f| f.0.clone()).collect()))
            .collect(),
        main: p.fns.iter().position(|f| f.name == "main").unwrap_or(0),
    };
    for f in &p.fns {
        let code = Gen::function(&mut m, p, f)?;
        m.fns.push(code);
    }
    Ok(m)
}

struct Gen<'a> {
    m: &'a mut Module,
    p: &'a Program,
    ops: Vec<Op>,
    lines: Vec<u32>,
    line: usize,
    /// Next free temporary register.
    top: usize,
    max: usize,
    heap: Vec<bool>,
}

fn is_heap(t: &Type) -> bool {
    !matches!(t, Type::Int | Type::Float | Type::Bool | Type::Unit)
}

impl<'a> Gen<'a> {
    fn function(m: &mut Module, p: &Program, f: &Fun) -> CResult<Code> {
        let n = f.locals.len();
        let mut g = Gen {
            m,
            p,
            ops: Vec::new(),
            lines: Vec::new(),
            line: 1,
            top: n,
            max: n,
            heap: f.locals.iter().map(|l| is_heap(&l.1)).collect(),
        };
        g.block(&f.body)?;
        g.emit(Op::ReturnUnit);
        let heap = (0..g.max).filter(|i| g.heap.get(*i) == Some(&true)).map(|i| i as R).collect();
        Ok(Code { name: f.name.clone(), ops: g.ops, lines: g.lines, regs: g.max.max(1), heap })
    }

    fn emit(&mut self, op: Op) -> usize {
        self.ops.push(op);
        self.lines.push(self.line as u32);
        self.ops.len() - 1
    }

    fn temp(&mut self, ty: &Type) -> CResult<R> {
        let r = self.top;
        self.top += 1;
        self.max = self.max.max(self.top);
        if r >= R::MAX as usize {
            return Err((self.line, "this function is too large. Split it into smaller ones".into()));
        }
        if self.heap.len() <= r {
            self.heap.resize(r + 1, false);
        }
        self.heap[r] = self.heap[r] || is_heap(ty);
        Ok(r as R)
    }

    fn constant(&mut self, v: Value) -> u32 {
        let same = |a: &Value| match (a, &v) {
            (Value::Int(x), Value::Int(y)) => x == y,
            (Value::Float(x), Value::Float(y)) => x.to_bits() == y.to_bits(),
            (Value::Bool(x), Value::Bool(y)) => x == y,
            (Value::Str(x), Value::Str(y)) => x == y,
            _ => false,
        };
        if let Some(i) = self.m.consts.iter().position(same) {
            return i as u32;
        }
        self.m.consts.push(v);
        self.m.consts.len() as u32 - 1
    }

    fn here(&self) -> u32 {
        self.ops.len() as u32
    }

    fn patch(&mut self, at: usize) {
        let to = self.here();
        self.patch_to(at, to);
    }

    fn patch_to(&mut self, at: usize, to: u32) {
        use Op::*;
        match &mut self.ops[at] {
            Jump(t) | IfFalse(_, t) | IfTrue(_, t) | JLt(_, _, t) | JLe(_, _, t) | JEq(_, _, t) | JNe(_, _, t)
            | JLtK(_, _, t) | JLeK(_, _, t) | JGtK(_, _, t) | JGeK(_, _, t) | JEqK(_, _, t) | JNeK(_, _, t)
            | Loop(_, _, t) | Next(_, _, t) => *t = to,
            other => unreachable!("{:?} is not a jump", other),
        }
    }

    fn block(&mut self, body: &[St]) -> CResult<()> {
        for s in body {
            let top = self.top;
            self.stmt(s)?;
            self.top = top;
        }
        Ok(())
    }

    fn stmt(&mut self, s: &St) -> CResult<()> {
        match s {
            St::Let(slot, e) => self.into(e, *slot as R)?,
            St::Set(var, path, e, line) => {
                self.line = *line;
                let slot = local(*var);
                if path.is_empty() {
                    return self.assign(slot, e);
                }
                let base = self.top as R;
                let mut hops = Vec::new();
                for step in path {
                    match step {
                        Step::Field(i, _) => hops.push(Hop::Field(*i)),
                        Step::Index(i) => {
                            let t = self.temp(&Type::Int)?;
                            self.into(i, t)?;
                            hops.push(Hop::Index(t - base));
                        }
                    }
                }
                let v = self.temp(&e.ty)?;
                self.into(e, v)?;
                self.line = *line;
                self.m.paths.push(hops);
                self.emit(Op::Store(slot, v, self.m.paths.len() as u32 - 1));
            }
            St::If(branches, els) => {
                let mut ends = Vec::new();
                for (i, (cond, body)) in branches.iter().enumerate() {
                    let skips = self.jump_if(cond, false)?;
                    self.block(body)?;
                    if i + 1 < branches.len() || els.is_some() {
                        ends.push(self.emit(Op::Jump(0)));
                    }
                    for s in skips {
                        self.patch(s);
                    }
                }
                if let Some(body) = els {
                    self.block(body)?;
                }
                for e in ends {
                    self.patch(e);
                }
            }
            St::Range(slot, start, end, body) => {
                // The counter is separate from the loop variable's slot only in
                // name: the variable is immutable, so they can share it.
                let i = *slot as R;
                self.into(start, i)?;
                let stop = self.temp(&Type::Int)?;
                self.into(end, stop)?;
                let skip = self.emit(Op::JLe(stop, i, 0));
                let head = self.here();
                self.block(body)?;
                self.emit(Op::Loop(i, stop, head));
                self.patch(skip);
            }
            St::Each(slot, index, list, body) => {
                let l = self.temp(&list.ty)?;
                self.into(list, l)?;
                let at = self.temp(&Type::Int)?;
                self.emit(Op::Int(at, -1));
                let head = self.here();
                let out = self.emit(Op::Next(*slot as R, l, 0));
                if let Some(ix) = index {
                    self.emit(Op::Mov(*ix as R, at));
                }
                self.block(body)?;
                self.emit(Op::Jump(head));
                self.patch(out);
            }
            St::While(cond, body) => {
                let outs = self.jump_if(cond, false)?;
                let head = self.here();
                self.block(body)?;
                for j in self.jump_if(cond, true)? {
                    self.patch_to(j, head);
                }
                for o in outs {
                    self.patch(o);
                }
            }
            St::Return(None) => {
                self.emit(Op::ReturnUnit);
            }
            St::Return(Some(e)) => {
                let r = self.expr(e)?;
                self.emit(Op::Return(r));
            }
            St::Expr(e) => {
                self.expr(e)?;
            }
            St::Send(_) | St::Goto(_) | St::Toast(..) | St::Write(_) | St::More(_) => {
                unreachable!("only apps can do this, and they never reach the bld runtime")
            }
        }
        Ok(())
    }

    /// `x = x + text` and `xs = xs.add(item)` grow in place.
    fn assign(&mut self, slot: R, e: &Ex) -> CResult<()> {
        let same = |x: &Ex| matches!(x.kind, Ek::Var(v) if local(v) == slot);
        match &e.kind {
            Ek::Bin(BinOp::Add, l, r) if l.ty == Type::Str && same(l) => {
                let r = self.expr(r)?;
                self.emit(Op::Append(slot, r));
            }
            Ek::Method(Method::Add, base, args) if same(base) => {
                let v = self.expr(&args[0])?;
                self.emit(Op::Push(slot, v));
            }
            _ => self.into(e, slot)?,
        }
        Ok(())
    }

    /// Evaluate into whichever register is cheapest and say which one.
    fn expr(&mut self, e: &Ex) -> CResult<R> {
        match &e.kind {
            Ek::Var(v) => return Ok(local(*v)),
            Ek::Call(f, args) => {
                let r = self.call(*f, args, e)?;
                self.top = r as usize + 1;
                return Ok(r);
            }
            _ => {}
        }
        let t = self.temp(&e.ty)?;
        self.into(e, t)?;
        Ok(t)
    }

    /// Evaluate a run of values into neighbouring registers.
    fn run(&mut self, items: &[&Ex]) -> CResult<R> {
        let base = self.top as R;
        for e in items {
            let t = self.temp(&e.ty)?;
            self.into(e, t)?;
        }
        Ok(base)
    }

    fn into(&mut self, e: &Ex, d: R) -> CResult<()> {
        let top = self.top;
        self.line = e.line;
        match &e.kind {
            Ek::Int(v) if i32::try_from(*v).is_ok() => {
                self.emit(Op::Int(d, *v as i32));
            }
            Ek::Int(v) => {
                let k = self.constant(Value::Int(*v));
                self.emit(Op::Const(d, k));
            }
            Ek::Float(v) => {
                let k = self.constant(Value::Float(*v));
                self.emit(Op::Const(d, k));
            }
            Ek::Str(s) => {
                let k = self.constant(Value::Str(Rc::new(s.clone())));
                self.emit(Op::Const(d, k));
            }
            Ek::Bool(b) => {
                let k = self.constant(Value::Bool(*b));
                self.emit(Op::Const(d, k));
            }
            Ek::Var(v) => {
                if local(*v) != d {
                    self.emit(Op::Mov(d, local(*v)));
                }
            }
            Ek::Neg(x) => {
                let r = self.expr(x)?;
                self.line = e.line;
                self.emit(if x.ty == Type::Float { Op::NegF(d, r) } else { Op::NegI(d, r) });
            }
            Ek::Not(x) => {
                let r = self.expr(x)?;
                self.emit(Op::Not(d, r));
            }
            Ek::Bin(op @ (BinOp::And | BinOp::Or), l, r) => {
                // d may be a variable that the right side reads, so work in a
                // temporary and move at the end.
                let t = self.temp(&Type::Bool)?;
                self.into(l, t)?;
                let j = self.emit(if *op == BinOp::And { Op::IfFalse(t, 0) } else { Op::IfTrue(t, 0) });
                self.into(r, t)?;
                self.patch(j);
                self.emit(Op::Mov(d, t));
            }
            Ek::Bin(op, l, r) => self.binary(*op, l, r, d, e.line)?,
            Ek::Call(f, args) => {
                let r = self.call(*f, args, e)?;
                self.emit(Op::Mov(d, r));
            }
            Ek::Print(x) => {
                let r = self.expr(x)?;
                self.emit(Op::Print(r));
            }
            Ek::Field(b, i) => {
                let r = self.expr(b)?;
                self.emit(Op::Field(d, r, *i as R));
            }
            Ek::Struct(id, fields) => {
                let n = self.p.structs[*id].fields.len();
                let base = self.top as R;
                for i in 0..n {
                    let ty = self.p.structs[*id].fields[i].1.clone();
                    self.temp(&ty)?;
                }
                for (i, x) in fields {
                    self.into(x, base + *i as R)?;
                }
                self.emit(Op::Struct(d, base, *id as u32));
            }
            Ek::List(items) => {
                let base = self.run(&items.iter().collect::<Vec<_>>())?;
                self.emit(Op::List(d, base, items.len() as u32));
            }
            Ek::Index(b, i) => {
                let b = self.expr(b)?;
                let i = self.expr(i)?;
                self.line = e.line;
                self.emit(Op::Index(d, b, i));
            }
            Ek::Query(q, list, item, rule) => {
                // One loop over the list. `out` gathers the result (or, for
                // sortBy, the keys to sort by).
                let l = self.temp(&list.ty)?;
                self.into(list, l)?;
                let at = self.temp(&Type::Int)?;
                self.emit(Op::Int(at, -1));
                let item = *item as R;
                let gathers = if *q == Query::SortBy { Type::List(Box::new(rule.ty.clone())) } else { e.ty.clone() };
                let out = self.temp(&gathers)?;
                let float = rule.ty == Type::Float;
                match q {
                    Query::Filter | Query::Map | Query::SortBy => self.emit(Op::List(out, out, 0)),
                    Query::Any | Query::All => {
                        let k = self.constant(Value::Bool(*q == Query::All));
                        self.emit(Op::Const(out, k))
                    }
                    Query::Sum if float => {
                        let k = self.constant(Value::Float(0.0));
                        self.emit(Op::Const(out, k))
                    }
                    Query::Count | Query::Sum => self.emit(Op::Int(out, 0)),
                };
                let head = self.here();
                let leave = self.emit(Op::Next(item, l, 0));
                let mut done = vec![leave];
                match q {
                    Query::Filter | Query::Count => {
                        let skip = self.jump_if(rule, false)?;
                        self.emit(if *q == Query::Filter { Op::Push(out, item) } else { Op::AddIK(out, out, 1) });
                        skip.into_iter().for_each(|s| self.patch(s));
                    }
                    Query::Map | Query::SortBy => {
                        let v = self.expr(rule)?;
                        self.emit(Op::Push(out, v));
                    }
                    Query::Any | Query::All => {
                        // The answer is known as soon as one item decides it.
                        let on = self.jump_if(rule, *q == Query::All)?;
                        let k = self.constant(Value::Bool(*q == Query::Any));
                        self.emit(Op::Const(out, k));
                        done.push(self.emit(Op::Jump(0)));
                        on.into_iter().for_each(|s| self.patch(s));
                    }
                    Query::Sum => {
                        let v = self.expr(rule)?;
                        self.line = e.line;
                        self.emit(if float { Op::AddF(out, out, v) } else { Op::AddI(out, out, v) });
                    }
                }
                self.emit(Op::Jump(head));
                done.into_iter().for_each(|j| self.patch(j));
                self.emit(if *q == Query::SortBy { Op::SortBy(d, l, out) } else { Op::Mov(d, out) });
            }
            Ek::Method(Method::ListLen, b, _) => {
                let r = self.expr(b)?;
                self.emit(Op::Len(d, r));
            }
            Ek::Method(m, b, args) => {
                let mut all: Vec<&Ex> = vec![b];
                all.extend(args.iter());
                let base = self.run(&all)?;
                self.line = e.line;
                self.emit(Op::Method(d, base, *m));
            }
            Ek::Template(pieces) => {
                let base = self.top as R;
                for p in pieces {
                    match p {
                        Piece::Text(s) => {
                            let t = self.temp(&Type::Str)?;
                            let k = self.constant(Value::Str(Rc::new(s.clone())));
                            self.emit(Op::Const(t, k));
                        }
                        Piece::Value(x) => {
                            let t = self.temp(&x.ty)?;
                            self.into(x, t)?;
                        }
                    }
                }
                self.emit(Op::Text(d, base, pieces.len() as u32));
            }
            Ek::Action(..) | Ek::Incoming | Ek::Host(..) => unreachable!("app-only code never reaches the bld runtime"),
        }
        self.top = top;
        Ok(())
    }

    /// Emit a call and say which register its result lands in.
    fn call(&mut self, f: usize, args: &[Ex], e: &Ex) -> CResult<R> {
        let args: Vec<&Ex> = args.iter().collect();
        // Reserve one register for the result even with no arguments.
        let base = if args.is_empty() { self.temp(&e.ty)? } else { self.run(&args)? };
        self.mark(base, &e.ty);
        self.line = e.line;
        self.emit(Op::Call(base, f as u32));
        Ok(base)
    }

    fn mark(&mut self, r: R, ty: &Type) {
        self.heap[r as usize] = self.heap[r as usize] || is_heap(ty);
    }

    fn binary(&mut self, op: BinOp, l: &Ex, r: &Ex, d: R, line: usize) -> CResult<()> {
        use BinOp::*;
        if l.ty == Type::Int {
            let k = match (op, &r.kind) {
                (Add, Ek::Int(k)) => small(*k),
                (Sub, Ek::Int(k)) => k.checked_neg().and_then(small),
                _ => None,
            };
            if let Some(k) = k {
                let a = self.expr(l)?;
                self.line = line;
                self.emit(Op::AddIK(d, a, k));
                return Ok(());
            }
        }
        let a = self.expr(l)?;
        let b = self.expr(r)?;
        self.line = line;
        let op = match (op, &l.ty) {
            (Add, Type::Int) => Op::AddI(d, a, b),
            (Sub, Type::Int) => Op::SubI(d, a, b),
            (Mul, Type::Int) => Op::MulI(d, a, b),
            (Div, Type::Int) => Op::DivI(d, a, b),
            (Mod, Type::Int) => Op::ModI(d, a, b),
            (Add, Type::Float) => Op::AddF(d, a, b),
            (Sub, Type::Float) => Op::SubF(d, a, b),
            (Mul, Type::Float) => Op::MulF(d, a, b),
            (Div, Type::Float) => Op::DivF(d, a, b),
            (Mod, Type::Float) => Op::ModF(d, a, b),
            (Add, _) => Op::Concat(d, a, b),
            (Lt, Type::Int) => Op::LtI(d, a, b),
            (Le, Type::Int) => Op::LeI(d, a, b),
            (Gt, Type::Int) => Op::LtI(d, b, a),
            (Ge, Type::Int) => Op::LeI(d, b, a),
            (Lt, _) => Op::LtF(d, a, b),
            (Le, _) => Op::LeF(d, a, b),
            (Gt, _) => Op::LtF(d, b, a),
            (Ge, _) => Op::LeF(d, b, a),
            (Eq, _) => Op::Eq(d, a, b),
            (Ne, _) => {
                self.emit(Op::Eq(d, a, b));
                Op::Not(d, d)
            }
            (o, t) => unreachable!("{:?} on {:?}", o, t),
        };
        self.emit(op);
        Ok(())
    }

    /// Emit a jump taken when `cond` equals `when`. Returns the jumps to patch.
    fn jump_if(&mut self, cond: &Ex, when: bool) -> CResult<Vec<usize>> {
        use BinOp::*;
        let top = self.top;
        self.line = cond.line;
        let jumps = match &cond.kind {
            Ek::Not(x) => self.jump_if(x, !when)?,
            Ek::Bin(op @ (And | Or), l, r) => {
                // `a && b` is false as soon as a is; `a || b` true as soon as a is.
                let early = *op == Or;
                if when == early {
                    let mut j = self.jump_if(l, when)?;
                    j.extend(self.jump_if(r, when)?);
                    j
                } else {
                    let past = self.jump_if(l, early)?;
                    let j = self.jump_if(r, when)?;
                    for p in past {
                        self.patch(p);
                    }
                    j
                }
            }
            Ek::Bin(op, l, r) if l.ty == Type::Int && !matches!(op, Add | Sub | Mul | Div | Mod) => {
                let op = if when { *op } else { opposite(*op) };
                let k = if let Ek::Int(k) = r.kind { small(k) } else { None };
                let a = self.expr(l)?;
                let j = if let Some(k) = k {
                    match op {
                        Lt => Op::JLtK(a, k, 0),
                        Le => Op::JLeK(a, k, 0),
                        Gt => Op::JGtK(a, k, 0),
                        Ge => Op::JGeK(a, k, 0),
                        Eq => Op::JEqK(a, k, 0),
                        _ => Op::JNeK(a, k, 0),
                    }
                } else {
                    let b = self.expr(r)?;
                    match op {
                        Lt => Op::JLt(a, b, 0),
                        Le => Op::JLe(a, b, 0),
                        Gt => Op::JLt(b, a, 0),
                        Ge => Op::JLe(b, a, 0),
                        Eq => Op::JEq(a, b, 0),
                        _ => Op::JNe(a, b, 0),
                    }
                };
                vec![self.emit(j)]
            }
            _ => {
                let r = self.expr(cond)?;
                vec![self.emit(if when { Op::IfTrue(r, 0) } else { Op::IfFalse(r, 0) })]
            }
        };
        self.top = top;
        Ok(jumps)
    }
}

fn local(v: Var) -> R {
    match v {
        Var::Local(i) => i as R,
        Var::Global(_) => unreachable!("app state never reaches the bld runtime"),
    }
}

fn small(k: i64) -> Option<i16> {
    i16::try_from(k).ok()
}

fn opposite(op: BinOp) -> BinOp {
    use BinOp::*;
    match op {
        Lt => Ge,
        Ge => Lt,
        Gt => Le,
        Le => Gt,
        Eq => Ne,
        _ => Eq,
    }
}
