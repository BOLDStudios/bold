// The checked program. The type checker turns the syntax tree into this form,
// with every name resolved and every type known, and both backends (the bld
// virtual machine and the JavaScript generator for apps) read only this. That
// is what keeps a BOLD function behaving the same in a terminal and a browser.

use crate::parser::{BinOp, Type};

pub struct StructInfo {
    pub name: String,
    pub fields: Vec<(String, Type)>,
}

pub struct Fun {
    pub name: String,
    pub params: usize,
    /// Parameters first, then every other local, each with its own slot.
    pub locals: Vec<(String, Type)>,
    pub body: Vec<St>,
}

#[derive(Default)]
pub struct Program {
    pub structs: Vec<StructInfo>,
    pub fns: Vec<Fun>,
    pub actions: Vec<Fun>,
}

#[derive(Clone, Debug)]
pub struct Ex {
    pub ty: Type,
    pub line: usize,
    pub kind: Ek,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Var {
    Local(usize),
    /// App state or a derived value.
    Global(usize),
}

#[derive(Clone, Debug)]
pub enum Ek {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
    Var(Var),
    Neg(Box<Ex>),
    Not(Box<Ex>),
    Bin(BinOp, Box<Ex>, Box<Ex>),
    Call(usize, Vec<Ex>),
    Action(usize, Vec<Ex>),
    Print(Box<Ex>),
    Field(Box<Ex>, usize),
    /// Struct id, then (field index, value) in the order they were written.
    Struct(usize, Vec<(usize, Ex)>),
    List(Vec<Ex>),
    Index(Box<Ex>, Box<Ex>),
    Method(Method, Box<Ex>, Vec<Ex>),
    Template(Vec<Piece>),
    /// A list method that applies a rule to each item: the list, the local
    /// that holds the item, and the rule.
    Query(Query, Box<Ex>, usize, Box<Ex>),
    /// The new value of a bound input. Only the app layer creates this.
    Incoming,
    /// Something only an app can do, such as reading the clock.
    Host(Host, Vec<Ex>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Host {
    /// Milliseconds since 1970.
    Now,
    Date,
    Time,
    Ago,
    SignIn,
    SignUp,
    SignOut,
    ResetPassword,
    /// Finish a sign-in with the code that was sent.
    EnterCode,
    /// Choose a new password after opening the link from an email.
    NewPassword,
    ChangePassword,
    Rename,
    /// Sign in with BOLD One.
    One,
    /// Offer to put the app on this device.
    Install,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Query {
    Filter,
    Map,
    SortBy,
    Any,
    All,
    Count,
    Sum,
}

#[derive(Clone, Debug)]
pub enum Piece {
    Text(String),
    Value(Ex),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Method {
    StrLen,
    Upper,
    Lower,
    Trim,
    StrContains,
    Split,
    StrToInt,
    StrToFloat,
    /// Made safe to place inside a web address.
    Encoded,
    IntToFloat,
    FloatToInt,
    Format,
    ListLen,
    Add,
    RemoveAt,
    Reversed,
    Take,
    ListContains,
    Join,
}

#[derive(Clone, Debug)]
pub enum Step {
    Field(usize, String),
    Index(Ex),
}

#[derive(Clone, Debug)]
pub enum St {
    Let(usize, Ex),
    Set(Var, Vec<Step>, Ex, usize),
    If(Vec<(Ex, Vec<St>)>, Option<Vec<St>>),
    Range(usize, Ex, Ex, Vec<St>),
    Each(usize, Option<usize>, Ex, Vec<St>),
    While(Ex, Vec<St>),
    Return(Option<Ex>),
    Expr(Ex),
    /// Send a request. Only actions in apps create this.
    Send(Box<Send>),
    /// Open a page of the app: its address, or None to go back.
    Goto(Option<Ex>),
    /// Say something briefly, perhaps with a button that runs an action.
    Toast(Ex, Option<(Ex, Ex)>),
    /// Add to, change or remove from a collection (by number) of shared data.
    Write(Box<Save>),
    /// Show the next page of the shared data in this global.
    More(usize),
}

#[derive(Clone, Debug)]
pub struct Save {
    pub kind: crate::parser::Write,
    pub collection: usize,
    pub item: Ex,
    /// The action to run once it is saved, and whether it takes the item.
    pub then: Option<(usize, bool)>,
    /// The action to run with the reason if it fails.
    pub els: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct Send {
    pub body: Option<Ex>,
    pub url: Ex,
    pub method: &'static str,
    /// The action to run with the answer, and the type the answer must have
    /// if that action takes it.
    pub then: Option<(usize, Option<Type>)>,
    /// The action to run with the reason if the send fails.
    pub els: Option<usize>,
}
