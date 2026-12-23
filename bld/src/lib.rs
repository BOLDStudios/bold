// The BOLD compiler as a library. The bld command line tool and the
// WebAssembly build used by the Playground are both thin layers over this.
//
// Designed and Developed by BOLD Studios.

pub mod app;
pub mod bundle;
pub mod codegen;
pub mod editor;
pub mod format;
pub mod ir;
pub mod json;
pub mod lexer;
pub mod parser;
pub mod standin;
pub mod typechecker;
#[cfg(target_arch = "wasm32")]
mod wasm;

/// One problem in a source file.
#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub kind: &'static str,
    pub line: usize,
    pub message: String,
}

fn issue(kind: &'static str, (line, message): (usize, String)) -> Issue {
    Issue { kind, line, message }
}

/// Lex, parse and check a core-language program.
pub fn check(source: &str) -> Result<ir::Program, Vec<Issue>> {
    let toks = lexer::lex(source).map_err(|e| vec![issue("syntax error", e)])?;
    let prog = parser::Parser::new(toks).parse_program().map_err(|e| vec![issue("parse error", e)])?;
    typechecker::Checker::check(&prog).map_err(|all| all.into_iter().map(|e| issue("type error", e)).collect())
}

/// Check, compile and run a core-language program.
pub fn run(source: &str, out: &mut dyn FnMut(&str), limit: Option<u64>) -> Result<(), Vec<Issue>> {
    let program = check(source)?;
    let module = codegen::compile(&program).map_err(|e| vec![issue("compile error", e)])?;
    codegen::vm::run(&module, out, limit).map_err(|e| vec![issue("runtime error", e)])
}

/// Compile a core-language program to a standalone JavaScript file.
pub fn to_js(source: &str) -> Result<String, Vec<Issue>> {
    Ok(codegen::js::program(&check(source)?))
}

/// Compile an app to a single HTML file.
pub fn build(source: &str) -> Result<app::Built, Vec<Issue>> {
    build_with(source, &app::Options::default())
}

pub fn build_with(source: &str, options: &app::Options) -> Result<app::Built, Vec<Issue>> {
    app::compile(source, options).map_err(|all| all.into_iter().map(|e| issue("error", e)).collect())
}
