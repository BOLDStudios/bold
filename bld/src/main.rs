// bld, the CLI for BOLD, the in-house programming language of BOLD Ventures.
// Built in Rust. One binary, no runtime dependencies.
//
//   bld run <file>.bold            check and execute a program
//   bld build <file>.bold [dir]    build an app (or a program, as JavaScript)
//   bld dev <file>.bold [port]     serve an app and reload it on every save
//   bld check <file>.bold          check only
//   bld fmt <file>.bold            normalize indentation in place
//   bld base <file>.bold           what an app keeps in BOLD Base
//   bld base push <file>.bold      set that up in your database
//   bld lsp                        the language server editors talk to
//
// Designed and Developed by BOLD Studios.

mod base;
mod data;
mod dev;
mod lsp;

use bld::bundle::{self, Bundle};
use bld::{app, codegen, Issue};
use std::fs;
use std::io::{self, BufWriter, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::exit;
use std::time::Instant;

/// Colors for a person at a terminal. Plain text when the output is going to
/// a file or another program, or when NO_COLOR is set.
struct Paint {
    gold: &'static str,
    red: &'static str,
    green: &'static str,
    dim: &'static str,
    reset: &'static str,
}

fn paint() -> &'static Paint {
    static PAINT: std::sync::OnceLock<Paint> = std::sync::OnceLock::new();
    PAINT.get_or_init(|| {
        if io::stdout().is_terminal() && io::stderr().is_terminal() && std::env::var_os("NO_COLOR").is_none() {
            Paint { gold: "\x1b[38;5;179m", red: "\x1b[31m", green: "\x1b[32m", dim: "\x1b[2m", reset: "\x1b[0m" }
        } else {
            Paint { gold: "", red: "", green: "", dim: "", reset: "" }
        }
    })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if matches!(args.get(1).map(|s| s.as_str()), Some("--version" | "-V" | "version")) {
        println!("bld {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if args.get(1).map(|s| s.as_str()) == Some("lsp") {
        lsp::serve();
    }
    if args.len() < 3 {
        usage();
        exit(1);
    }
    let cmd = args[1].as_str();
    if cmd == "base" {
        let push = args[2] == "push";
        let file = args.get(if push { 3 } else { 2 }).unwrap_or_else(|| fail("name the app, such as: bld base push app.bold"));
        let site = args.iter().position(|a| a == "--site").map(|i| args.get(i + 1).map_or("", |s| s.as_str()));
        base::command(file, push, site);
        return;
    }
    let file = args[2].as_str();
    if !["run", "build", "dev", "check", "fmt"].contains(&cmd) {
        fail(&format!("unknown command: {}", cmd));
    }
    if !file.ends_with(".bold") {
        fail("BOLD source files end in .bold");
    }
    if cmd == "fmt" {
        let source = fs::read_to_string(file).unwrap_or_else(|e| fail(&format!("cannot read {}: {}", file, e)));
        let formatted = bld::format::format(&source);
        if formatted == source {
            println!("{}ok{}    {} already formatted", paint().green, paint().reset, file);
        } else {
            fs::write(file, &formatted).unwrap_or_else(|e| fail(&format!("cannot write {}: {}", file, e)));
            println!("{}ok{}    formatted {}", paint().green, paint().reset, file);
        }
        return;
    }
    let source = open(file);
    let is_app = app::is_app(&source.text);
    if !is_app && bundle::is_part(&source.text) {
        fail(&format!("{} is part of an app. Use the file that starts with app, and imports this one", file));
    }

    match cmd {
        "run" if is_app => fail(&format!("{} is an app. Use: bld dev {}  (or bld build {})", file, file, file)),
        "run" => run(&source, file),
        "build" => {
            let dir = args.get(3).map(PathBuf::from);
            build(&source, file, is_app, dir)
        }
        "dev" if !is_app => fail(&format!("{} is a program, not an app. Use: bld run {}", file, file)),
        "dev" => {
            let live = args[3..].iter().any(|a| a == "--live");
            let port = args[3..].iter().find(|a| *a != "--live");
            let port = port.map_or(4321, |p| p.parse().unwrap_or_else(|_| fail("the port must be a number")));
            dev::serve(Path::new(file), port, live)
        }
        _ => {
            let t0 = Instant::now();
            let what = if is_app {
                // An app that is not connected to a real database yet still checks clean.
                let options = app::Options { base: Some("dev".into()), ..Default::default() };
                let b = bld::build_with(&source.text, &options).unwrap_or_else(|e| report(&source, &e));
                format!("{} page(s)", b.pages.len())
            } else {
                let p = bld::check(&source.text).unwrap_or_else(|e| report(&source, &e));
                format!("{} function(s), {} struct(s)", p.fns.len(), p.structs.len())
            };
            println!("{}ok{}    {} compiles clean ({}) in {:?}", paint().green, paint().reset, file, what, t0.elapsed());
        }
    }
}

/// Read a file and everything it imports, or say what is missing and stop.
fn open(file: &str) -> Bundle {
    if let Err(e) = fs::read_to_string(file) {
        fail(&format!("cannot read {}: {}", file, e));
    }
    gather(Path::new(file)).unwrap_or_else(|(b, gaps)| {
        for (at, line, message) in &gaps {
            eprintln!("{}error{} [{}:{}] {}", paint().red, paint().reset, b.files[*at], line, message);
        }
        exit(1)
    })
}

pub fn gather(file: &Path) -> Result<Bundle, (Bundle, Vec<bundle::Gap>)> {
    bundle::gather(&file.to_string_lossy(), &mut |path| fs::read_to_string(path).map_err(|e| format!("cannot read {}: {}", path, e)))
}

/// The runs of lines of an app split across files. The names end up in the
/// page, for its error messages, so they start at the folder of the app and
/// say nothing about the computer it was built on.
pub fn runs(source: &Bundle) -> Vec<(usize, String, usize)> {
    let home = Path::new(&source.files[0]).parent().unwrap_or(Path::new(""));
    let short = |f: &str| {
        let f = Path::new(f);
        let name = f.strip_prefix(home).ok().or(f.file_name().map(Path::new)).unwrap_or(f);
        name.to_string_lossy().replace('\\', "/")
    };
    source.runs().into_iter().map(|(at, file, line)| (at, short(&source.files[file]), line)).collect()
}

fn run(source: &Bundle, file: &str) {
    let program = bld::check(&source.text).unwrap_or_else(|e| report(source, &e));
    let module = codegen::compile(&program)
        .unwrap_or_else(|(line, message)| report(source, &[Issue { kind: "compile error", line, message }]));
    let mut out = BufWriter::new(io::stdout().lock());
    let t0 = Instant::now();
    let result = codegen::vm::run(
        &module,
        &mut |line| {
            // A closed pipe (bld run x.bold | head) is a normal way to stop.
            if writeln!(out, "{}", line).is_err() {
                exit(0);
            }
        },
        None,
    );
    let took = t0.elapsed();
    let _ = out.flush();
    match result {
        Ok(()) => eprintln!("{}{} finished in {:?}{}", paint().dim, file, took, paint().reset),
        Err((line, message)) => report(source, &[Issue { kind: "runtime error", line, message }]),
    }
}

fn build(source: &Bundle, file: &str, is_app: bool, dir: Option<PathBuf>) {
    let t0 = Instant::now();
    let path = Path::new(file);
    let dir = dir.unwrap_or_else(|| path.parent().unwrap_or(Path::new("")).join("dist"));
    let mut beside = Vec::new();
    let (name, text, what) = if is_app {
        let options = app::Options { base: None, runs: runs(source), trying: false, files: true };
        let b = bld::build_with(&source.text, &options).unwrap_or_else(|e| report(source, &e));
        beside = b.files;
        ("index.html".to_string(), b.html, format!("\"{}\", {} page(s)", b.name, b.pages.len()))
    } else {
        let js = bld::to_js(&source.text).unwrap_or_else(|e| report(source, &e));
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        (format!("{}.js", stem), js, "program".to_string())
    };
    let took = t0.elapsed();
    let out = dir.join(name);
    let size = text.len() as f64 / 1024.0;
    fs::create_dir_all(&dir)
        .and_then(|_| fs::write(&out, text))
        .unwrap_or_else(|e| fail(&format!("cannot write {}: {}", out.display(), e)));
    for (name, data) in &beside {
        fs::write(dir.join(name), data).unwrap_or_else(|e| fail(&format!("cannot write {}: {}", dir.join(name).display(), e)));
    }
    println!("{}ok{}    built {} in {:?}", paint().green, paint().reset, what, took);
    println!("{}out{}   {} ({:.1} KB)", paint().dim, paint().reset, out.display(), size);
    if !beside.is_empty() {
        println!("{}out{}   and what a phone or computer needs to install it: {} files beside it", paint().dim, paint().reset, beside.len());
    }
}

pub fn fail(msg: &str) -> ! {
    eprintln!("{}error{} {}", paint().red, paint().reset, msg);
    exit(1)
}

pub fn report(source: &Bundle, issues: &[Issue]) -> ! {
    for i in issues {
        let (at, line) = source.place(i.line);
        eprintln!("{}{}{} [{}:{}] {}", paint().red, i.kind, paint().reset, source.files[at], line, i.message);
        if let Some(text) = source.text.lines().nth(i.line.saturating_sub(1)) {
            eprintln!("  {}{} |{} {}", paint().gold, line, paint().reset, text.trim_end());
        }
    }
    if issues.len() > 1 {
        eprintln!("{} problems found", issues.len());
    }
    exit(1)
}

fn usage() {
    eprintln!("{}bld{} {}, the CLI for the BOLD programming language", paint().gold, paint().reset, env!("CARGO_PKG_VERSION"));
    eprintln!("Usage:");
    eprintln!("  bld run <file>.bold            check and execute a program");
    eprintln!("  bld build <file>.bold [dir]    build an app, or a program as JavaScript");
    eprintln!("  bld dev <file>.bold [port]     serve an app and reload it on every save.");
    eprintln!("                                 Accounts and shared data stay on this computer;");
    eprintln!("                                 add --live to use the app's real BOLD Base");
    eprintln!("  bld check <file>.bold          report problems without running");
    eprintln!("  bld fmt <file>.bold            format source in place");
    eprintln!("  bld base <file>.bold           show what an app keeps in BOLD Base");
    eprintln!("  bld base push <file>.bold      set that up in your database");
    eprintln!("  bld lsp                        start the language server for editors");
}
