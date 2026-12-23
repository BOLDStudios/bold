// The bld virtual machine: runs the bytecode from mod.rs.
//
// Values are 16 bytes. Text, lists and structs are reference counted and copied
// only when someone else still holds them, so BOLD code always sees plain
// values while loops that grow a list or a text stay fast.

use super::{Code, Hop, Module, Op};
use crate::ir::Method;
use std::rc::Rc;

/// Calls nested deeper than this are treated as runaway recursion.
const MAX_DEPTH: usize = 200_000;

#[derive(Clone, Debug)]
pub enum Value {
    Unit,
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(Rc<String>),
    List(Rc<Vec<Value>>),
    Struct(Rc<Record>),
}

#[derive(Clone, Debug)]
pub struct Record {
    id: u32,
    fields: Vec<Value>,
}

type RResult<T> = Result<T, (usize, String)>;

/// The registers of the running function: a window onto the value stack.
///
/// Every register number comes from the code generator, which records the
/// highest one it used as `Code::regs`, and the stack always holds at least
/// that many values past the window's start. Skipping the bounds check on each
/// access is what makes the main loop fast; debug builds and tests keep it.
struct Regs {
    start: *mut Value,
    len: usize,
}

impl Regs {
    fn new(stack: &mut Vec<Value>, base: usize, len: usize) -> Regs {
        if stack.len() < base + len {
            let want = (stack.len() * 2).max(base + len);
            stack.resize(want, Value::Unit);
        }
        Regs { start: stack[base..].as_mut_ptr(), len }
    }
    fn span(&mut self, at: usize, n: usize) -> &mut [Value] {
        assert!(at + n <= self.len);
        // SAFETY: inside the window, checked on the line above.
        unsafe { std::slice::from_raw_parts_mut(self.start.add(at), n) }
    }
}

impl std::ops::Index<usize> for Regs {
    type Output = Value;
    #[inline(always)]
    fn index(&self, i: usize) -> &Value {
        debug_assert!(i < self.len);
        // SAFETY: see the type's description.
        unsafe { &*self.start.add(i) }
    }
}

impl std::ops::IndexMut<usize> for Regs {
    #[inline(always)]
    fn index_mut(&mut self, i: usize) -> &mut Value {
        debug_assert!(i < self.len);
        // SAFETY: see the type's description.
        unsafe { &mut *self.start.add(i) }
    }
}

struct Frame {
    func: usize,
    pc: usize,
    base: usize,
}

/// Run a compiled program. `out` receives each printed line. With a step
/// `limit`, a program that never ends is stopped (the playground uses this).
pub fn run(m: &Module, out: &mut dyn FnMut(&str), limit: Option<u64>) -> RResult<()> {
    match limit {
        Some(n) => exec::<true>(m, out, n),
        None => exec::<false>(m, out, 0),
    }
}

macro_rules! int {
    ($r:expr) => {
        match &$r {
            Value::Int(v) => *v,
            _ => unreachable!("the type checker proved this is an Int"),
        }
    };
}
macro_rules! float {
    ($r:expr) => {
        match &$r {
            Value::Float(v) => *v,
            _ => unreachable!("the type checker proved this is a Float"),
        }
    };
}
macro_rules! boolean {
    ($r:expr) => {
        matches!(&$r, Value::Bool(true))
    };
}

fn exec<const LIMITED: bool>(m: &Module, out: &mut dyn FnMut(&str), mut fuel: u64) -> RResult<()> {
    let mut stack: Vec<Value> = vec![Value::Unit; 1024];
    let mut frames: Vec<Frame> = Vec::new();
    let mut func = m.main;
    let mut code: &Code = &m.fns[func];
    let mut base = 0usize;
    let mut pc = 0usize;
    let mut r = Regs::new(&mut stack, base, code.regs);

    loop {
        let op = code.ops[pc];
        pc += 1;

        macro_rules! fail {
            ($($arg:tt)*) => {
                return Err((code.lines[pc - 1] as usize, format!($($arg)*)))
            };
        }
        macro_rules! checked {
            ($d:expr, $v:expr) => {
                match $v {
                    Some(v) => r[$d as usize] = Value::Int(v),
                    None => fail!("this number is too large for an Int"),
                }
            };
        }
        macro_rules! jump {
            ($cond:expr, $t:expr) => {
                if $cond {
                    if LIMITED && ($t as usize) < pc {
                        fuel = fuel.saturating_sub(1);
                        if fuel == 0 {
                            fail!("stopped: this program ran too long");
                        }
                    }
                    pc = $t as usize;
                }
            };
        }

        match op {
            Op::Mov(d, s) => r[d as usize] = r[s as usize].clone(),
            Op::Int(d, v) => r[d as usize] = Value::Int(v as i64),
            Op::Const(d, k) => r[d as usize] = m.consts[k as usize].clone(),
            Op::AddI(d, a, b) => checked!(d, int!(r[a as usize]).checked_add(int!(r[b as usize]))),
            Op::SubI(d, a, b) => checked!(d, int!(r[a as usize]).checked_sub(int!(r[b as usize]))),
            Op::MulI(d, a, b) => checked!(d, int!(r[a as usize]).checked_mul(int!(r[b as usize]))),
            Op::DivI(d, a, b) => {
                let (x, y) = (int!(r[a as usize]), int!(r[b as usize]));
                if y == 0 {
                    fail!("division by zero");
                }
                checked!(d, x.checked_div(y))
            }
            Op::ModI(d, a, b) => {
                let (x, y) = (int!(r[a as usize]), int!(r[b as usize]));
                if y == 0 {
                    fail!("modulo by zero");
                }
                r[d as usize] = Value::Int(x.wrapping_rem(y));
            }
            Op::AddIK(d, a, k) => checked!(d, int!(r[a as usize]).checked_add(k as i64)),
            Op::AddF(d, a, b) => r[d as usize] = Value::Float(float!(r[a as usize]) + float!(r[b as usize])),
            Op::SubF(d, a, b) => r[d as usize] = Value::Float(float!(r[a as usize]) - float!(r[b as usize])),
            Op::MulF(d, a, b) => r[d as usize] = Value::Float(float!(r[a as usize]) * float!(r[b as usize])),
            Op::DivF(d, a, b) => r[d as usize] = Value::Float(float!(r[a as usize]) / float!(r[b as usize])),
            Op::ModF(d, a, b) => r[d as usize] = Value::Float(float!(r[a as usize]) % float!(r[b as usize])),
            Op::NegI(d, a) => checked!(d, int!(r[a as usize]).checked_neg()),
            Op::NegF(d, a) => r[d as usize] = Value::Float(-float!(r[a as usize])),
            Op::Not(d, a) => r[d as usize] = Value::Bool(!boolean!(r[a as usize])),
            Op::Concat(d, a, b) => {
                let (x, y) = (text(&r[a as usize]), text(&r[b as usize]));
                let mut s = String::with_capacity(x.len() + y.len());
                s.push_str(x);
                s.push_str(y);
                r[d as usize] = Value::Str(Rc::new(s));
            }
            Op::Append(d, a) => {
                let more = r[a as usize].clone();
                if let Value::Str(s) = &mut r[d as usize] {
                    if d == a {
                        *s = Rc::new(format!("{0}{0}", s));
                    } else {
                        Rc::make_mut(s).push_str(text(&more));
                    }
                }
            }
            Op::LtI(d, a, b) => r[d as usize] = Value::Bool(int!(r[a as usize]) < int!(r[b as usize])),
            Op::LeI(d, a, b) => r[d as usize] = Value::Bool(int!(r[a as usize]) <= int!(r[b as usize])),
            Op::LtF(d, a, b) => r[d as usize] = Value::Bool(float!(r[a as usize]) < float!(r[b as usize])),
            Op::LeF(d, a, b) => r[d as usize] = Value::Bool(float!(r[a as usize]) <= float!(r[b as usize])),
            Op::Eq(d, a, b) => r[d as usize] = Value::Bool(equal(&r[a as usize], &r[b as usize])),
            Op::Jump(t) => jump!(true, t),
            Op::IfFalse(a, t) => jump!(!boolean!(r[a as usize]), t),
            Op::IfTrue(a, t) => jump!(boolean!(r[a as usize]), t),
            Op::JLt(a, b, t) => jump!(int!(r[a as usize]) < int!(r[b as usize]), t),
            Op::JLe(a, b, t) => jump!(int!(r[a as usize]) <= int!(r[b as usize]), t),
            Op::JEq(a, b, t) => jump!(int!(r[a as usize]) == int!(r[b as usize]), t),
            Op::JNe(a, b, t) => jump!(int!(r[a as usize]) != int!(r[b as usize]), t),
            Op::JLtK(a, k, t) => jump!(int!(r[a as usize]) < k as i64, t),
            Op::JLeK(a, k, t) => jump!(int!(r[a as usize]) <= k as i64, t),
            Op::JGtK(a, k, t) => jump!(int!(r[a as usize]) > k as i64, t),
            Op::JGeK(a, k, t) => jump!(int!(r[a as usize]) >= k as i64, t),
            Op::JEqK(a, k, t) => jump!(int!(r[a as usize]) == k as i64, t),
            Op::JNeK(a, k, t) => jump!(int!(r[a as usize]) != k as i64, t),
            Op::Loop(i, end, t) => {
                let next = int!(r[i as usize]) + 1;
                if next < int!(r[end as usize]) {
                    r[i as usize] = Value::Int(next);
                    jump!(true, t);
                }
            }
            Op::Next(d, l, t) => {
                let at = int!(r[l as usize + 1]) + 1;
                let item = match &r[l as usize] {
                    Value::List(items) => items.get(at as usize).cloned(),
                    _ => None,
                };
                match item {
                    Some(v) => {
                        r[l as usize + 1] = Value::Int(at);
                        r[d as usize] = v;
                    }
                    None => pc = t as usize,
                }
            }
            Op::Call(at, f) => {
                if frames.len() >= MAX_DEPTH {
                    fail!("{} called itself more than {} times without finishing", m.fns[f as usize].name, MAX_DEPTH);
                }
                if LIMITED {
                    fuel = fuel.saturating_sub(1);
                    if fuel == 0 {
                        fail!("stopped: this program ran too long");
                    }
                }
                frames.push(Frame { func, pc, base });
                base += at as usize;
                func = f as usize;
                code = &m.fns[func];
                pc = 0;
                r = Regs::new(&mut stack, base, code.regs);
            }
            Op::Return(_) | Op::ReturnUnit => {
                // The function is over, so its result can be moved, not copied.
                let v = match op {
                    Op::Return(a) => std::mem::take(&mut r[a as usize]),
                    _ => Value::Unit,
                };
                for h in &code.heap {
                    r[*h as usize] = Value::Unit;
                }
                r[0] = v;
                match frames.pop() {
                    None => return Ok(()),
                    Some(f) => {
                        func = f.func;
                        code = &m.fns[func];
                        pc = f.pc;
                        base = f.base;
                        r = Regs::new(&mut stack, base, code.regs);
                    }
                }
            }
            Op::Print(a) => {
                let mut s = String::new();
                show(m, &r[a as usize], &mut s);
                out(&s);
            }
            Op::Field(d, a, i) => {
                let v = match &r[a as usize] {
                    Value::Struct(s) => s.fields[i as usize].clone(),
                    _ => unreachable!("the type checker proved this is a struct"),
                };
                r[d as usize] = v;
            }
            Op::Struct(d, at, id) => {
                let n = m.structs[id as usize].1.len();
                let at = at as usize;
                let fields = r.span(at, n).iter_mut().map(std::mem::take).collect();
                r[d as usize] = Value::Struct(Rc::new(Record { id, fields }));
            }
            Op::List(d, at, n) => {
                let at = at as usize;
                let items = r.span(at, n as usize).iter_mut().map(std::mem::take).collect();
                r[d as usize] = Value::List(Rc::new(items));
            }
            Op::Index(d, a, i) => {
                let i = int!(r[i as usize]);
                let items = list(&r[a as usize]);
                match usize::try_from(i).ok().and_then(|i| items.get(i)) {
                    Some(v) => {
                        let v = v.clone();
                        r[d as usize] = v
                    }
                    None => fail!("{}", outside(i, items.len())),
                }
            }
            Op::Len(d, a) => r[d as usize] = Value::Int(list(&r[a as usize]).len() as i64),
            Op::Push(d, a) => {
                let v = r[a as usize].clone();
                if let Value::List(items) = &mut r[d as usize] {
                    Rc::make_mut(items).push(v);
                }
            }
            Op::SortBy(d, a, k) => {
                let (items, keys) = (list(&r[a as usize]), list(&r[k as usize]));
                let mut order: Vec<usize> = (0..items.len()).collect();
                order.sort_by(|x, y| before(&keys[*x], &keys[*y]));
                let sorted = order.into_iter().map(|i| items[i].clone()).collect();
                r[d as usize] = Value::List(Rc::new(sorted));
            }
            Op::Store(d, at, path) => {
                let hops = &m.paths[path as usize];
                let indexes = hops.iter().filter(|h| matches!(h, Hop::Index(_))).count();
                let first = at as usize - indexes;
                let v = std::mem::take(&mut r[at as usize]);
                let steps: Vec<Result<usize, i64>> = hops
                    .iter()
                    .map(|h| match h {
                        Hop::Field(i) => Ok(*i),
                        Hop::Index(k) => Err(int!(r[first + *k as usize])),
                    })
                    .collect();
                if let Err(msg) = store(&mut r[d as usize], &steps, v) {
                    fail!("{}", msg);
                }
            }
            Op::Method(d, at, method) => {
                let at = at as usize;
                let n = 2.min(r.len - at);
                match call(method, r.span(at, n)) {
                    Ok(v) => r[d as usize] = v,
                    Err(msg) => fail!("{}", msg),
                }
            }
            Op::Text(d, at, n) => {
                let mut s = String::new();
                for v in r.span(at as usize, n as usize).iter() {
                    show(m, v, &mut s);
                }
                r[d as usize] = Value::Str(Rc::new(s));
            }
        }
    }
}

impl Default for Value {
    fn default() -> Value {
        Value::Unit
    }
}

fn text(v: &Value) -> &str {
    match v {
        Value::Str(s) => s,
        _ => unreachable!("the type checker proved this is a String"),
    }
}

fn list(v: &Value) -> &Vec<Value> {
    match v {
        Value::List(l) => l,
        _ => unreachable!("the type checker proved this is a list"),
    }
}

fn outside(i: i64, len: usize) -> String {
    match len {
        0 => format!("there is no item {}: the list is empty", i),
        1 => format!("there is no item {}: the list has 1 item, numbered 0", i),
        n => format!("there is no item {}: the list has {} items, numbered 0 to {}", i, n, n - 1),
    }
}

fn store(place: &mut Value, steps: &[Result<usize, i64>], v: Value) -> Result<(), String> {
    match (steps.split_first(), place) {
        (None, place) => {
            *place = v;
            Ok(())
        }
        (Some((Ok(i), rest)), Value::Struct(s)) => store(&mut Rc::make_mut(s).fields[*i], rest, v),
        (Some((Err(i), rest)), Value::List(l)) => {
            let len = l.len();
            match usize::try_from(*i).ok().filter(|i| *i < len) {
                Some(i) => store(&mut Rc::make_mut(l)[i], rest, v),
                None => Err(outside(*i, len)),
            }
        }
        _ => unreachable!("the type checker proved this path exists"),
    }
}

fn call(method: Method, a: &[Value]) -> Result<Value, String> {
    let string = |s: String| Value::Str(Rc::new(s));
    Ok(match method {
        Method::StrLen => Value::Int(text(&a[0]).chars().count() as i64),
        Method::Upper => string(text(&a[0]).to_uppercase()),
        Method::Lower => string(text(&a[0]).to_lowercase()),
        Method::Trim => string(text(&a[0]).trim().to_string()),
        Method::StrContains => Value::Bool(text(&a[0]).contains(text(&a[1]))),
        Method::Split => {
            let (s, sep) = (text(&a[0]), text(&a[1]));
            let parts: Vec<Value> = if sep.is_empty() {
                s.chars().map(|c| string(c.to_string())).collect()
            } else {
                s.split(sep).map(|p| string(p.to_string())).collect()
            };
            Value::List(Rc::new(parts))
        }
        Method::Encoded => {
            let mut out = String::new();
            for b in text(&a[0]).bytes() {
                if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
                    out.push(b as char);
                } else {
                    out.push_str(&format!("%{:02X}", b));
                }
            }
            string(out)
        }
        Method::StrToInt => Value::Int(parse_int(text(&a[0])).unwrap_or(int!(a[1]))),
        Method::StrToFloat => Value::Float(parse_float(text(&a[0])).unwrap_or(float!(a[1]))),
        Method::IntToFloat => Value::Float(int!(a[0]) as f64),
        Method::FloatToInt => {
            let v = float!(a[0]).trunc();
            if !(-9.2e18..=9.2e18).contains(&v) {
                return Err("this number is too large for an Int".into());
            }
            Value::Int(v as i64)
        }
        Method::Format => string(format_float(float!(a[0]), int!(a[1]))?),
        Method::ListLen => Value::Int(list(&a[0]).len() as i64),
        Method::Add => {
            let mut items = list(&a[0]).clone();
            items.push(a[1].clone());
            Value::List(Rc::new(items))
        }
        Method::RemoveAt => {
            let (items, i) = (list(&a[0]), int!(a[1]));
            match usize::try_from(i).ok().filter(|i| *i < items.len()) {
                Some(i) => {
                    let mut items = items.clone();
                    items.remove(i);
                    Value::List(Rc::new(items))
                }
                None => return Err(outside(i, items.len())),
            }
        }
        Method::Reversed => Value::List(Rc::new(list(&a[0]).iter().rev().cloned().collect())),
        Method::Take => {
            let items = list(&a[0]);
            let n = int!(a[1]).clamp(0, items.len() as i64) as usize;
            Value::List(Rc::new(items[..n].to_vec()))
        }
        Method::ListContains => Value::Bool(list(&a[0]).iter().any(|x| equal(x, &a[1]))),
        Method::Join => {
            let parts: Vec<&str> = list(&a[0]).iter().map(text).collect();
            string(parts.join(text(&a[1])))
        }
    })
}

/// The order sortBy puts two keys in. Text is compared the way browsers
/// compare it, so a program sorts the same in bld and in an app, and a Float
/// that is not a number goes last.
fn before(a: &Value, b: &Value) -> std::cmp::Ordering {
    use std::cmp::Ordering::*;
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => x.cmp(y),
        (Value::Str(x), Value::Str(y)) => x.encode_utf16().cmp(y.encode_utf16()),
        (Value::Float(x), Value::Float(y)) => match (x.is_nan(), y.is_nan()) {
            (true, true) => Equal,
            (true, false) => Greater,
            (false, true) => Less,
            _ => x.partial_cmp(y).unwrap_or(Equal),
        },
        _ => Equal,
    }
}

/// Digits with an optional sign, nothing else.
fn parse_int(s: &str) -> Option<i64> {
    s.trim().parse().ok()
}

fn parse_float(s: &str) -> Option<f64> {
    let s = s.trim();
    let digits = s.strip_prefix(['+', '-']).unwrap_or(s);
    let (whole, frac) = digits.split_once('.').unwrap_or((digits, "0"));
    let ok = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    if ok(whole) && ok(frac) {
        s.parse().ok()
    } else {
        None
    }
}

/// Fixed decimals, with halves rounded away from zero.
fn format_float(v: f64, places: i64) -> Result<String, String> {
    if !(0..=20).contains(&places) {
        return Err("format takes 0 to 20 decimal places".into());
    }
    if !v.is_finite() || v.abs() >= 1e21 {
        return Ok(show_float(v));
    }
    let places = places as usize;
    // Print more digits than needed, then round by hand: Rust rounds exact
    // halves to even, but people (and browsers) expect 0.125 to become 0.13.
    let long = format!("{:.*}", places + 30, v.abs());
    let cut = long.len() - 30;
    let up = long.as_bytes()[cut] >= b'5';
    let mut digits: Vec<u8> = long.as_bytes()[..cut].to_vec();
    if up {
        let mut i = digits.len();
        loop {
            if i == 0 {
                digits.insert(0, b'1');
                break;
            }
            i -= 1;
            match digits[i] {
                b'.' => continue,
                b'9' => digits[i] = b'0',
                _ => {
                    digits[i] += 1;
                    break;
                }
            }
        }
    }
    let mut s = String::from_utf8(digits).unwrap_or_default();
    if s.ends_with('.') {
        s.pop();
    }
    if v < 0.0 {
        s.insert(0, '-');
    }
    Ok(s)
}

fn show_float(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{:.1}", v)
    } else {
        format!("{}", v)
    }
}

fn show(m: &Module, v: &Value, out: &mut String) {
    match v {
        Value::Unit => out.push_str("()"),
        Value::Int(v) => out.push_str(&v.to_string()),
        Value::Float(v) => out.push_str(&show_float(*v)),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Str(s) => out.push_str(s),
        Value::List(items) => {
            out.push('[');
            for (i, x) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                show(m, x, out);
            }
            out.push(']');
        }
        Value::Struct(s) => {
            let (name, names) = &m.structs[s.id as usize];
            let mut order: Vec<usize> = (0..names.len()).collect();
            order.sort_by(|a, b| names[*a].cmp(&names[*b]));
            out.push_str(name);
            out.push_str(" { ");
            for (n, i) in order.into_iter().enumerate() {
                if n > 0 {
                    out.push_str(", ");
                }
                out.push_str(&names[i]);
                out.push_str(": ");
                show(m, &s.fields[i], out);
            }
            out.push_str(" }");
        }
    }
}

fn equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => x == y,
        (Value::Float(x), Value::Float(y)) => x == y,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Str(x), Value::Str(y)) => x == y,
        (Value::List(x), Value::List(y)) => x.len() == y.len() && x.iter().zip(y.iter()).all(|(a, b)| equal(a, b)),
        (Value::Struct(x), Value::Struct(y)) => {
            x.id == y.id && x.fields.iter().zip(&y.fields).all(|(a, b)| equal(a, b))
        }
        (Value::Unit, Value::Unit) => true,
        _ => false,
    }
}
