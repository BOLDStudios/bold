// BOLD parser: consumes tokens and produces the Abstract Syntax Tree.
// Phase 2 of the bld compiler pipeline.

use crate::lexer::{Part, Tok, Token};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Type {
    Int,
    Float,
    Str,
    Bool,
    Unit,
    Struct(String),
    List(Box<Type>),
    /// The type of something that already failed to check, or of the items in
    /// an empty list. It fits anywhere, so one mistake reports once.
    Unknown,
}

impl Type {
    pub fn from_name(name: &str) -> Type {
        match name {
            "Int" => Type::Int,
            "Float" => Type::Float,
            "String" => Type::Str,
            "Bool" => Type::Bool,
            "Unit" => Type::Unit,
            other => Type::Struct(other.to_string()),
        }
    }
    pub fn name(&self) -> String {
        match self {
            Type::Int => "Int".into(),
            Type::Float => "Float".into(),
            Type::Str => "String".into(),
            Type::Bool => "Bool".into(),
            Type::Unit => "Unit".into(),
            Type::Struct(s) => s.clone(),
            Type::List(t) => format!("[{}]", t.name()),
            Type::Unknown => "Unknown".into(),
        }
    }
    pub fn known(&self) -> bool {
        match self {
            Type::Unknown => false,
            Type::List(t) => t.known(),
            _ => true,
        }
    }
    /// Can a value of type `other` go where `self` is expected?
    pub fn fits(&self, other: &Type) -> bool {
        match (self, other) {
            (Type::Unknown, _) | (_, Type::Unknown) => true,
            (Type::List(a), Type::List(b)) => a.fits(b),
            (a, b) => a == b,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
    And,
    Or,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnOp {
    Neg,
    Not,
}

#[derive(Debug, Clone)]
pub enum Expr {
    Int(i64, usize),
    Float(f64, usize),
    Str(String, usize),
    Bool(bool, usize),
    Var(String, usize),
    Unary(UnOp, Box<Expr>, usize),
    Bin(BinOp, Box<Expr>, Box<Expr>, usize),
    Call(String, Vec<Expr>, usize),
    ModCall(String, String, Vec<Expr>, usize),
    Field(Box<Expr>, String, usize),
    StructLit(String, Vec<(String, Expr)>, usize),
    Template(Vec<Chunk>, usize),
    List(Vec<Expr>, usize),
    Index(Box<Expr>, Box<Expr>, usize),
    Method(Box<Expr>, String, Vec<Expr>, usize),
    /// `item => rule`, given to list methods such as filter.
    Lambda(String, Box<Expr>, usize),
}

/// One piece of an interpolated string.
#[derive(Debug, Clone)]
pub enum Chunk {
    Text(String),
    Value(Expr),
}

/// One step of an assignment target: `deals[0].name` is Index then Field.
#[derive(Debug, Clone)]
pub enum Seg {
    Field(String),
    Index(Expr),
}

impl Expr {
    pub fn line(&self) -> usize {
        match self {
            Expr::Int(_, l)
            | Expr::Float(_, l)
            | Expr::Str(_, l)
            | Expr::Bool(_, l)
            | Expr::Var(_, l)
            | Expr::Unary(_, _, l)
            | Expr::Bin(_, _, _, l)
            | Expr::Call(_, _, l)
            | Expr::ModCall(_, _, _, l)
            | Expr::Field(_, _, l)
            | Expr::StructLit(_, _, l)
            | Expr::Template(_, l)
            | Expr::List(_, l)
            | Expr::Index(_, _, l)
            | Expr::Method(_, _, _, l)
            | Expr::Lambda(_, _, l) => *l,
        }
    }
}

/// What a write does to a collection of shared data.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Write {
    Add,
    Change,
    Remove,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Let {
        name: String,
        ty: Option<Type>,
        expr: Expr,
        mutable: bool,
        line: usize,
    },
    Assign {
        name: String,
        path: Vec<Seg>,
        expr: Expr,
        line: usize,
    },
    If {
        branches: Vec<(Expr, Vec<Stmt>)>,
        els: Option<Vec<Stmt>>,
    },
    For {
        var: String,
        start: Expr,
        end: Expr,
        body: Vec<Stmt>,
        line: usize,
    },
    /// `for deal in deals` or `for deal, i in deals`
    Each {
        var: String,
        index: Option<String>,
        list: Expr,
        body: Vec<Stmt>,
        line: usize,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
    },
    Return {
        expr: Option<Expr>,
        line: usize,
    },
    ExprStmt(Expr),
    /// `goto Post(3)`, or `goto back` (apps only)
    Goto {
        page: String,
        args: Vec<Expr>,
        line: usize,
    },
    /// `toast "Deleted" "Undo" do restore(post)` (apps only)
    Toast {
        text: Expr,
        action: Option<(Expr, Box<Stmt>)>,
        line: usize,
    },
    /// `add post to posts`, `change post in posts`, `remove post from posts`
    /// (apps only)
    Write {
        kind: Write,
        item: Expr,
        to: String,
        then: Option<String>,
        els: Option<String>,
        line: usize,
    },
    /// `more feed`: show the next page of shared data (apps only)
    More(String, usize),
    /// `send body to address as "PATCH" then done else failed` (apps only)
    Send {
        body: Option<Expr>,
        to: Expr,
        method: Option<String>,
        then: Option<String>,
        els: Option<String>,
        line: usize,
    },
}

#[derive(Debug, Clone)]
pub struct FnDef {
    pub name: String,
    pub params: Vec<(String, Type)>,
    pub ret: Type,
    pub body: Vec<Stmt>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct StructDef {
    pub name: String,
    pub fields: Vec<(String, Type)>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct Program {
    pub imports: Vec<(String, usize)>,
    pub structs: Vec<StructDef>,
    pub fns: Vec<FnDef>,
}

pub struct Parser {
    toks: Vec<Token>,
    pos: usize,
    struct_names: HashSet<String>,
    depth: usize,
}

/// Code nested deeper than this is refused rather than risking the stack.
const MAX_NESTING: usize = 100;
/// Longest run of operators or dots in one expression.
const MAX_CHAIN: usize = 300;

pub fn struct_names(toks: &[Token]) -> HashSet<String> {
    let mut names = HashSet::new();
    for w in toks.windows(2) {
        if w[0].tok == Tok::Struct {
            if let Tok::Ident(n) = &w[1].tok {
                names.insert(n.clone());
            }
        }
    }
    names
}

type PResult<T> = Result<T, (usize, String)>;

impl Parser {
    pub fn new(toks: Vec<Token>) -> Parser {
        // Pre-scan for struct names so struct literals can be told apart
        // from block-opening braces (the `if x {` ambiguity).
        let struct_names = struct_names(&toks);
        Parser::with_structs(toks, struct_names)
    }

    pub fn with_structs(toks: Vec<Token>, struct_names: HashSet<String>) -> Parser {
        Parser {
            toks,
            pos: 0,
            struct_names,
            depth: 0,
        }
    }

    fn link(&self, n: &mut usize) -> PResult<()> {
        *n += 1;
        if *n > MAX_CHAIN {
            return Err((self.line(), "this expression is too long. Split it with a few let lines".into()));
        }
        Ok(())
    }

    fn nested<T>(&mut self, inner: impl FnOnce(&mut Parser) -> PResult<T>) -> PResult<T> {
        if self.depth == MAX_NESTING {
            return Err((self.line(), "this is nested too deeply. Split it into smaller pieces".into()));
        }
        self.depth += 1;
        let r = inner(self);
        self.depth -= 1;
        r
    }

    pub fn peek(&self) -> &Tok {
        &self.toks[self.pos].tok
    }
    /// True when the next token starts a new line.
    fn at_line_start(&self) -> bool {
        self.toks[self.pos].first
    }
    pub fn line(&self) -> usize {
        self.toks[self.pos].line
    }
    pub fn next(&mut self) -> Tok {
        let t = self.toks[self.pos].tok.clone();
        if self.pos < self.toks.len() - 1 {
            self.pos += 1;
        }
        t
    }
    pub fn expect(&mut self, t: Tok, what: &str) -> PResult<()> {
        if *self.peek() == t {
            self.next();
            Ok(())
        } else {
            Err((self.line(), format!("expected {}, found {}", what, self.peek().show())))
        }
    }
    pub fn ident(&mut self, what: &str) -> PResult<String> {
        match self.peek().clone() {
            Tok::Ident(n) => {
                self.next();
                Ok(n)
            }
            other => Err((self.line(), format!("expected {}, found {}", what, other.show()))),
        }
    }

    pub fn parse_program(&mut self) -> PResult<Program> {
        let mut prog = Program {
            imports: Vec::new(),
            structs: Vec::new(),
            fns: Vec::new(),
        };
        loop {
            match self.peek().clone() {
                Tok::Eof => break,
                Tok::Import => {
                    let line = self.line();
                    self.next();
                    if let Tok::Str(file) = self.peek() {
                        // bld gathers imported files before anything is parsed.
                        return Err((line, format!("import \"{}\" needs the files next to this one. Build it with bld, on its own line at the left", file)));
                    }
                    let name = self.ident("module name after import")?;
                    prog.imports.push((name, line));
                }
                Tok::Struct => {
                    let s = self.parse_struct()?;
                    prog.structs.push(s);
                }
                Tok::Fn => {
                    let f = self.parse_fn()?;
                    prog.fns.push(f);
                }
                other => {
                    return Err((
                        self.line(),
                        format!(
                            "expected fn, struct, or import at top level, found {}",
                            other.show()
                        ),
                    ))
                }
            }
        }
        Ok(prog)
    }

    pub fn parse_type(&mut self) -> PResult<Type> {
        self.nested(|p| p.parse_type_inner())
    }

    fn parse_type_inner(&mut self) -> PResult<Type> {
        if *self.peek() == Tok::LBracket {
            self.next();
            let inner = self.parse_type()?;
            self.expect(Tok::RBracket, "] to close the list type")?;
            return Ok(Type::List(Box::new(inner)));
        }
        let n = self.ident("a type name")?;
        Ok(Type::from_name(&n))
    }

    pub fn parse_struct(&mut self) -> PResult<StructDef> {
        let line = self.line();
        self.expect(Tok::Struct, "struct")?;
        let name = self.ident("struct name")?;
        self.expect(Tok::LBrace, "{ after struct name")?;
        let mut fields = Vec::new();
        while *self.peek() != Tok::RBrace {
            let fname = self.ident("field name")?;
            self.expect(Tok::Colon, ": after field name")?;
            let fty = self.parse_type()?;
            fields.push((fname, fty));
            if *self.peek() == Tok::Comma {
                self.next();
            }
        }
        self.expect(Tok::RBrace, "} to close struct")?;
        Ok(StructDef { name, fields, line })
    }

    fn parse_fn(&mut self) -> PResult<FnDef> {
        self.expect(Tok::Fn, "fn")?;
        self.parse_fn_rest()
    }

    /// Everything after the `fn` (or `action`) keyword.
    pub fn parse_fn_rest(&mut self) -> PResult<FnDef> {
        let line = self.line();
        let name = self.ident("function name")?;
        self.expect(Tok::LParen, "( after function name")?;
        let mut params = Vec::new();
        while *self.peek() != Tok::RParen {
            let pname = self.ident("parameter name")?;
            self.expect(Tok::Colon, ": after parameter name")?;
            let pty = self.parse_type()?;
            params.push((pname, pty));
            if *self.peek() == Tok::Comma {
                self.next();
            }
        }
        self.expect(Tok::RParen, ") to close parameters")?;
        let ret = if *self.peek() == Tok::Arrow {
            self.next();
            self.parse_type()?
        } else {
            Type::Unit
        };
        let body = self.parse_block()?;
        Ok(FnDef {
            name,
            params,
            ret,
            body,
            line,
        })
    }

    /// Is this word the start of a statement such as `add post to posts`, not
    /// a variable or function with the same name? It is when another word
    /// follows it on the same line.
    fn starts_word(&self, word: &str) -> bool {
        let next = &self.toks[(self.pos + 1).min(self.toks.len() - 1)];
        let text = matches!(next.tok, Tok::Str(_) | Tok::Template(_));
        !next.first
            && match word {
                "toast" => text || matches!(next.tok, Tok::Ident(_)),
                "goto" | "add" | "change" | "remove" | "more" => matches!(next.tok, Tok::Ident(_)),
                _ => false,
            }
    }

    /// `then saved else failed`, both optional.
    fn parse_outcomes(&mut self) -> PResult<(Option<String>, Option<String>)> {
        let (mut then, mut els) = (None, None);
        if matches!(self.peek(), Tok::Ident(w) if w == "then") {
            self.next();
            then = Some(self.ident("the action to run when the server answers")?);
        }
        if *self.peek() == Tok::Else {
            self.next();
            els = Some(self.ident("the action to run if it fails")?);
        }
        Ok((then, els))
    }

    fn parse_word(&mut self, word: &str, line: usize) -> PResult<Stmt> {
        self.next();
        match word {
            "goto" => {
                let page = self.ident("a page name after goto")?;
                let args = if *self.peek() == Tok::LParen && !self.at_line_start() { self.parse_args()? } else { vec![] };
                Ok(Stmt::Goto { page, args, line })
            }
            "toast" => {
                let text = self.parse_expr()?;
                let mut action = None;
                if matches!(self.peek(), Tok::Str(_) | Tok::Template(_)) && !self.at_line_start() {
                    let label = self.parse_expr()?;
                    if !matches!(self.peek(), Tok::Ident(w) if w == "do") {
                        return Err((line, "the button of a toast needs something to do, such as: toast \"Deleted\" \"Undo\" do restore()".into()));
                    }
                    self.next();
                    action = Some((label, Box::new(self.nested(|p| p.parse_stmt())?)));
                }
                Ok(Stmt::Toast { text, action, line })
            }
            "more" => Ok(Stmt::More(self.ident("the name of shared data after more")?, line)),
            _ => {
                let (kind, link) = match word {
                    "add" => (Write::Add, "to"),
                    "change" => (Write::Change, "in"),
                    _ => (Write::Remove, "from"),
                };
                let item = self.parse_expr()?;
                let linked = match self.peek() {
                    Tok::Ident(w) => w == link,
                    Tok::In => link == "in",
                    _ => false,
                };
                if !linked {
                    return Err((line, format!("{0} needs {1} and a collection, such as: {0} post {1} posts", word, link)));
                }
                self.next();
                let to = self.ident(&format!("the name of a collection after {}", link))?;
                let (then, els) = self.parse_outcomes()?;
                Ok(Stmt::Write { kind, item, to, then, els, line })
            }
        }
    }

    /// Is the `send` here the statement, not a variable that happens to be
    /// called send? `send = 1` and `send.x` are a variable. After a bracket it
    /// is the statement only if `to` follows the closing bracket.
    fn starts_send(&self) -> bool {
        let mut at = self.pos + 1;
        match self.toks[at].tok {
            Tok::Assign | Tok::Dot => false,
            Tok::LParen | Tok::LBracket => {
                let mut depth = 0usize;
                loop {
                    match self.toks[at].tok {
                        Tok::LParen | Tok::LBracket => depth += 1,
                        Tok::RParen | Tok::RBracket => depth -= 1,
                        Tok::Eof => return false,
                        _ => {}
                    }
                    at += 1;
                    if depth == 0 {
                        return matches!(&self.toks[at].tok, Tok::Ident(w) if w == "to");
                    }
                }
            }
            _ => true,
        }
    }

    fn parse_block(&mut self) -> PResult<Vec<Stmt>> {
        self.nested(|p| p.parse_block_inner())
    }

    fn parse_block_inner(&mut self) -> PResult<Vec<Stmt>> {
        self.expect(Tok::LBrace, "{ to open a block")?;
        let mut stmts = Vec::new();
        while *self.peek() != Tok::RBrace {
            if *self.peek() == Tok::Eof {
                return Err((self.line(), "unexpected end of file inside a block, missing }".into()));
            }
            stmts.push(self.parse_stmt()?);
        }
        self.expect(Tok::RBrace, "} to close a block")?;
        Ok(stmts)
    }

    pub fn parse_stmt(&mut self) -> PResult<Stmt> {
        let line = self.line();
        match self.peek().clone() {
            Tok::Let | Tok::Mut => {
                let mutable = *self.peek() == Tok::Mut;
                self.next();
                if !mutable && *self.peek() == Tok::Mut {
                    return Err((line, "write mut on its own: mut n = 0 for something that changes, let n = 0 for something that does not".into()));
                }
                let name = self.ident("variable name")?;
                let ty = if *self.peek() == Tok::Colon {
                    self.next();
                    Some(self.parse_type()?)
                } else {
                    None
                };
                self.expect(Tok::Assign, "= in declaration")?;
                let expr = self.parse_expr()?;
                Ok(Stmt::Let {
                    name,
                    ty,
                    expr,
                    mutable,
                    line,
                })
            }
            Tok::If => {
                self.next();
                let mut branches = Vec::new();
                let cond = self.parse_expr_no_struct()?;
                let body = self.parse_block()?;
                branches.push((cond, body));
                let mut els = None;
                while *self.peek() == Tok::Else {
                    self.next();
                    if *self.peek() == Tok::If {
                        self.next();
                        let c = self.parse_expr_no_struct()?;
                        let b = self.parse_block()?;
                        branches.push((c, b));
                    } else {
                        els = Some(self.parse_block()?);
                        break;
                    }
                }
                Ok(Stmt::If { branches, els })
            }
            Tok::For => {
                self.next();
                let var = self.ident("loop variable")?;
                let index = if *self.peek() == Tok::Comma {
                    self.next();
                    Some(self.ident("index name after the comma")?)
                } else {
                    None
                };
                self.expect(Tok::In, "in")?;
                let start = self.parse_range_bound()?;
                if *self.peek() != Tok::DotDot {
                    let body = self.parse_block()?;
                    return Ok(Stmt::Each { var, index, list: start, body, line });
                }
                if index.is_some() {
                    return Err((line, "a range has no separate index. Write: for i in 0..5".into()));
                }
                self.expect(Tok::DotDot, ".. in range")?;
                let end = self.parse_range_bound()?;
                let body = self.parse_block()?;
                Ok(Stmt::For {
                    var,
                    start,
                    end,
                    body,
                    line,
                })
            }
            Tok::While => {
                self.next();
                let cond = self.parse_expr_no_struct()?;
                let body = self.parse_block()?;
                Ok(Stmt::While { cond, body })
            }
            Tok::Return => {
                self.next();
                // The value belongs on the same line. Otherwise a bare return
                // would swallow (and run) the statement below it.
                let expr = if *self.peek() == Tok::RBrace || self.at_line_start() {
                    None
                } else {
                    Some(self.parse_expr()?)
                };
                Ok(Stmt::Return { expr, line })
            }
            Tok::Ident(word) if word == "send" && self.starts_send() => {
                self.next();
                let at_to = |p: &Parser| matches!(p.peek(), Tok::Ident(w) if w == "to");
                let twice = matches!(self.toks.get(self.pos + 1).map(|t| &t.tok), Some(Tok::Ident(w)) if w == "to");
                let body = if at_to(self) && !twice { None } else { Some(self.parse_expr()?) };
                if !at_to(self) {
                    return Err((line, "send needs to and an address, such as: send deal to \"https://...\"".into()));
                }
                self.next();
                let to = self.parse_expr()?;
                let mut method = None;
                if matches!(self.peek(), Tok::Ident(w) if w == "as") {
                    self.next();
                    method = match self.next() {
                        Tok::Str(m) => Some(m),
                        _ => return Err((line, "as takes \"POST\", \"PUT\", \"PATCH\" or \"DELETE\"".into())),
                    };
                }
                let (then, els) = self.parse_outcomes()?;
                Ok(Stmt::Send { body, to, method, then, els, line })
            }
            Tok::Ident(word) if self.starts_word(&word) => self.parse_word(&word, line),
            Tok::Ident(_) => {
                // assignment or expression statement
                let target = self.parse_expr()?;
                if *self.peek() != Tok::Assign {
                    return Ok(Stmt::ExprStmt(target));
                }
                let (name, path) = lvalue(target)?;
                self.next();
                let expr = self.parse_expr()?;
                Ok(Stmt::Assign { name, path, expr, line })
            }
            _ => {
                let e = self.parse_expr()?;
                Ok(Stmt::ExprStmt(e))
            }
        }
    }

    // Range bounds are simple expressions without `..` handling.
    fn parse_range_bound(&mut self) -> PResult<Expr> {
        self.parse_additive(false)
    }

    pub fn parse_expr(&mut self) -> PResult<Expr> {
        self.parse_or(true)
    }
    // In `if` and `while` conditions a `{` always opens the block,
    // so struct literals are not allowed at the top level there.
    fn parse_expr_no_struct(&mut self) -> PResult<Expr> {
        self.parse_or(false)
    }

    fn parse_or(&mut self, sl: bool) -> PResult<Expr> {
        let mut n = 0;
        let mut left = self.parse_and(sl)?;
        while *self.peek() == Tok::OrOr {
            self.link(&mut n)?;
            let line = self.line();
            self.next();
            let right = self.parse_and(sl)?;
            left = Expr::Bin(BinOp::Or, Box::new(left), Box::new(right), line);
        }
        Ok(left)
    }

    fn parse_and(&mut self, sl: bool) -> PResult<Expr> {
        let mut n = 0;
        let mut left = self.parse_equality(sl)?;
        while *self.peek() == Tok::AndAnd {
            self.link(&mut n)?;
            let line = self.line();
            self.next();
            let right = self.parse_equality(sl)?;
            left = Expr::Bin(BinOp::And, Box::new(left), Box::new(right), line);
        }
        Ok(left)
    }

    fn parse_equality(&mut self, sl: bool) -> PResult<Expr> {
        let mut n = 0;
        let mut left = self.parse_comparison(sl)?;
        loop {
            let op = match self.peek() {
                Tok::Eq => BinOp::Eq,
                Tok::Ne => BinOp::Ne,
                _ => break,
            };
            self.link(&mut n)?;
            let line = self.line();
            self.next();
            let right = self.parse_comparison(sl)?;
            left = Expr::Bin(op, Box::new(left), Box::new(right), line);
        }
        Ok(left)
    }

    fn parse_comparison(&mut self, sl: bool) -> PResult<Expr> {
        let mut n = 0;
        let mut left = self.parse_additive(sl)?;
        loop {
            let op = match self.peek() {
                Tok::Lt => BinOp::Lt,
                Tok::Gt => BinOp::Gt,
                Tok::Le => BinOp::Le,
                Tok::Ge => BinOp::Ge,
                _ => break,
            };
            self.link(&mut n)?;
            let line = self.line();
            self.next();
            let right = self.parse_additive(sl)?;
            left = Expr::Bin(op, Box::new(left), Box::new(right), line);
        }
        Ok(left)
    }

    fn parse_additive(&mut self, sl: bool) -> PResult<Expr> {
        let mut n = 0;
        let mut left = self.parse_multiplicative(sl)?;
        loop {
            let op = match self.peek() {
                Tok::Plus => BinOp::Add,
                Tok::Minus => BinOp::Sub,
                _ => break,
            };
            self.link(&mut n)?;
            let line = self.line();
            self.next();
            let right = self.parse_multiplicative(sl)?;
            left = Expr::Bin(op, Box::new(left), Box::new(right), line);
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self, sl: bool) -> PResult<Expr> {
        let mut n = 0;
        let mut left = self.parse_unary(sl)?;
        loop {
            let op = match self.peek() {
                Tok::Star => BinOp::Mul,
                Tok::Slash => BinOp::Div,
                Tok::Percent => BinOp::Mod,
                _ => break,
            };
            self.link(&mut n)?;
            let line = self.line();
            self.next();
            let right = self.parse_unary(sl)?;
            left = Expr::Bin(op, Box::new(left), Box::new(right), line);
        }
        Ok(left)
    }

    fn parse_unary(&mut self, sl: bool) -> PResult<Expr> {
        self.nested(|p| p.parse_unary_inner(sl))
    }

    fn parse_unary_inner(&mut self, sl: bool) -> PResult<Expr> {
        let line = self.line();
        match self.peek() {
            Tok::Minus => {
                self.next();
                // -2.5 is one number, so -2.5.format(0) formats minus 2.5.
                let pos = self.pos;
                match &mut self.toks[pos].tok {
                    Tok::Int(v) => *v = -*v,
                    Tok::Float(v) => *v = -*v,
                    _ => {
                        let e = self.parse_unary(sl)?;
                        return Ok(Expr::Unary(UnOp::Neg, Box::new(e), line));
                    }
                }
                self.parse_postfix(sl)
            }
            Tok::Bang => {
                self.next();
                let e = self.parse_unary(sl)?;
                Ok(Expr::Unary(UnOp::Not, Box::new(e), line))
            }
            _ => self.parse_postfix(sl),
        }
    }

    fn parse_postfix(&mut self, sl: bool) -> PResult<Expr> {
        let mut n = 0;
        let mut e = self.parse_primary(sl)?;
        loop {
            self.link(&mut n)?;
            if *self.peek() == Tok::LBracket && !self.at_line_start() {
                let line = self.line();
                self.next();
                let i = self.parse_expr()?;
                self.expect(Tok::RBracket, "] to close the index")?;
                e = Expr::Index(Box::new(e), Box::new(i), line);
            } else if *self.peek() == Tok::Dot {
                let line = self.line();
                self.next();
                let name = self.ident("field or method name after .")?;
                if *self.peek() == Tok::LParen {
                    let args = self.parse_args()?;
                    e = match e {
                        Expr::Var(module, _) if module == "system" => {
                            Expr::ModCall(module, name, args, line)
                        }
                        base => Expr::Method(Box::new(base), name, args, line),
                    };
                } else {
                    e = Expr::Field(Box::new(e), name, line);
                }
            } else {
                break;
            }
        }
        Ok(e)
    }

    pub fn parse_args(&mut self) -> PResult<Vec<Expr>> {
        self.expect(Tok::LParen, "(")?;
        let mut args = Vec::new();
        while *self.peek() != Tok::RParen {
            args.push(self.parse_expr()?);
            if *self.peek() == Tok::Comma {
                self.next();
            }
        }
        self.expect(Tok::RParen, ") to close arguments")?;
        Ok(args)
    }

    fn parse_primary(&mut self, sl: bool) -> PResult<Expr> {
        let line = self.line();
        match self.peek().clone() {
            Tok::Int(v) => {
                self.next();
                Ok(Expr::Int(v, line))
            }
            Tok::Float(v) => {
                self.next();
                Ok(Expr::Float(v, line))
            }
            Tok::Str(s) => {
                self.next();
                Ok(Expr::Str(s, line))
            }
            Tok::Template(parts) => {
                self.next();
                let mut chunks = Vec::new();
                for p in parts {
                    chunks.push(match p {
                        Part::Text(t) => Chunk::Text(t),
                        Part::Code(toks) => {
                            let mut sub = Parser::with_structs(toks, self.struct_names.clone());
                            sub.depth = self.depth;
                            let e = sub.parse_expr()?;
                            if *sub.peek() != Tok::Eof {
                                return Err((
                                    sub.line(),
                                    format!("unexpected {} inside {{ }} in this text", sub.peek().show()),
                                ));
                            }
                            Chunk::Value(e)
                        }
                    });
                }
                Ok(Expr::Template(chunks, line))
            }
            Tok::LBracket => {
                self.next();
                let mut items = Vec::new();
                while *self.peek() != Tok::RBracket {
                    items.push(self.parse_expr()?);
                    if *self.peek() == Tok::Comma {
                        self.next();
                    } else {
                        break;
                    }
                }
                self.expect(Tok::RBracket, ", or ] in this list")?;
                Ok(Expr::List(items, line))
            }
            Tok::True => {
                self.next();
                Ok(Expr::Bool(true, line))
            }
            Tok::False => {
                self.next();
                Ok(Expr::Bool(false, line))
            }
            Tok::LParen => {
                self.next();
                let e = self.parse_expr()?;
                self.expect(Tok::RParen, ") to close grouping")?;
                Ok(e)
            }
            Tok::Ident(name) => {
                self.next();
                if *self.peek() == Tok::FatArrow {
                    self.next();
                    let rule = self.parse_expr()?;
                    return Ok(Expr::Lambda(name, Box::new(rule), line));
                }
                if *self.peek() == Tok::LParen {
                    let args = self.parse_args()?;
                    return Ok(Expr::Call(name, args, line));
                }
                let literal = *self.peek() == Tok::LBrace && self.struct_names.contains(&name);
                if literal && !sl && self.toks.get(self.pos + 2).is_some_and(|t| t.tok == Tok::Colon) {
                    return Err((line, format!("put parentheses around this {}: ({} {{ ... }})", name, name)));
                }
                if literal && sl {
                    self.next(); // {
                    let mut fields = Vec::new();
                    while *self.peek() != Tok::RBrace {
                        let fname = self.ident("field name in struct literal")?;
                        self.expect(Tok::Colon, ": after field name")?;
                        let val = self.parse_expr()?;
                        fields.push((fname, val));
                        if *self.peek() == Tok::Comma {
                            self.next();
                        }
                    }
                    self.expect(Tok::RBrace, "} to close struct literal")?;
                    return Ok(Expr::StructLit(name, fields, line));
                }
                Ok(Expr::Var(name, line))
            }
            other => Err((line, format!("expected a value, found {}", other.show()))),
        }
    }
}

/// Turn `deals[0].name` into its variable and the steps to reach the target.
pub fn lvalue(e: Expr) -> PResult<(String, Vec<Seg>)> {
    match e {
        Expr::Var(n, _) => Ok((n, Vec::new())),
        Expr::Field(b, f, _) => {
            let (n, mut p) = lvalue(*b)?;
            p.push(Seg::Field(f));
            Ok((n, p))
        }
        Expr::Index(b, i, _) => {
            let (n, mut p) = lvalue(*b)?;
            p.push(Seg::Index(*i));
            Ok((n, p))
        }
        other => Err((other.line(), "only a variable, a field, or a list item can be assigned to".into())),
    }
}
