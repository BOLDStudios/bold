// The compiler's WebAssembly interface, used by the Playground and by
// bold-web/bld-web.js. Plain memory in, JSON out, no binding generator needed.

use crate::app::words;
use crate::bundle::{self, Bundle};
use crate::json::{quote, Json};
use crate::{app, editor, standin, Issue};

/// Reserve memory for the caller to write source text into.
#[no_mangle]
pub extern "C" fn bold_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// Release a result returned by `bold_compile`.
///
/// # Safety
/// `p` and `len` must come from `bold_compile`, once.
#[no_mangle]
pub unsafe extern "C" fn bold_free(p: *mut u8, len: usize) {
    drop(Vec::from_raw_parts(p, 0, len.max(1)));
}

/// Compile an app, or run a core program, and return JSON as (length, pointer)
/// packed into one number. Consumes the source buffer.
///
/// # Safety
/// `p` must come from `bold_alloc(len)` and hold `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn bold_compile(p: *mut u8, len: usize) -> u64 {
    let bytes = Vec::from_raw_parts(p, len, len.max(1));
    let json = compile(&String::from_utf8_lossy(&bytes));
    let mut out = json.into_bytes();
    out.shrink_to_fit();
    let packed = ((out.len() as u64) << 32) | out.as_mut_ptr() as u64;
    std::mem::forget(out);
    packed
}

/// Everything else a page with an editor needs, asked for in JSON. Consumes
/// the request, and answers like `bold_compile`.
///
///   {"op":"build","main":"app.bold","files":{"app.bold":"..."},"release":false}
///   {"op":"format","text":"..."}
///   {"op":"offers","main":...,"files":...,"before":"  goto "}
///   {"op":"explain","main":...,"files":...,"before":"  car","after":"d"}
///   {"op":"sample","store":{},"now":0}
///   {"op":"words"}, {"op":"version"}
///   {"op":"base","main":...,"files":...,"store":{},"body":"...","token":"","now":0,"seed":0}
///
/// # Safety
/// `p` must come from `bold_alloc(len)` and hold `len` bytes.
#[no_mangle]
pub unsafe extern "C" fn bold_call(p: *mut u8, len: usize) -> u64 {
    let bytes = Vec::from_raw_parts(p, len, len.max(1));
    let json = Json::parse(&String::from_utf8_lossy(&bytes)).map_or("null".into(), |r| call(&r));
    let mut out = json.into_bytes();
    out.shrink_to_fit();
    let packed = ((out.len() as u64) << 32) | out.as_mut_ptr() as u64;
    std::mem::forget(out);
    packed
}

/// Where a preview finds the stand-in for BOLD Base.
const STAND_IN: &str = "/__base";

fn call(r: &Json) -> String {
    let text = |k: &str| r.get(k).and_then(Json::text).unwrap_or("");
    let gather = || {
        bundle::gather(text("main"), &mut |path| {
            let found = r.get("files").and_then(|f| f.get(path)).and_then(Json::text);
            found.map(String::from).ok_or(format!("there is no file named {path}"))
        })
    };
    match text("op") {
        "format" => format!("{{\"text\":{}}}", quote(&crate::format::format(text("text")))),
        "build" => match gather() {
            // For release, the page is what bld build makes: no stand-ins.
            Ok(b) => build(&b, !matches!(r.get("release"), Some(Json::Bool(true)))),
            Err((b, gaps)) => {
                let errors: Vec<String> = gaps
                    .iter()
                    .map(|(f, line, m)| format!("{{\"kind\":\"error\",\"file\":{},\"line\":{line},\"message\":{}}}", quote(&b.files[*f]), quote(m)))
                    .collect();
                format!("{{\"ok\":false,\"kind\":\"app\",\"output\":\"\",\"files\":[],\"errors\":[{}]}}", errors.join(","))
            }
        },
        "words" => {
            let list = |all: &[(&str, &str)]| all.iter().map(|w| quote(w.0)).collect::<Vec<_>>().join(",");
            format!("{{\"top\":[{}],\"elements\":[{}],\"clauses\":[{}]}}", list(words::TOP), list(words::ELEMENTS), list(words::CLAUSES))
        }
        "sample" => standin::fresh(r.get("store").unwrap_or(&Json::Null), r.get("now").and_then(Json::whole).unwrap_or(0)).write(),
        "version" => quote(env!("CARGO_PKG_VERSION")),
        "offers" | "explain" => {
            let whole = match gather() {
                Ok(b) | Err((b, _)) => b.text,
            };
            let known = editor::names(&whole);
            if text("op") == "explain" {
                return editor::explain(text("before"), text("after"), &known)
                    .map_or("null".into(), |(_, word, says)| format!("{{\"word\":{},\"text\":{}}}", quote(&word), quote(&says)));
            }
            let all: Vec<String> = editor::offers(text("before"), &known)
                .iter()
                .map(|o| format!("{{\"label\":{},\"kind\":{},\"detail\":{}}}", quote(&o.label), o.kind, quote(&o.detail)))
                .collect();
            format!("[{}]", all.join(","))
        }
        "base" => {
            let options = app::Options { base: Some(STAND_IN.into()), ..Default::default() };
            let collections = gather().ok().and_then(|b| crate::build_with(&b.text, &options).ok()).map_or(vec![], |b| b.collections);
            let mut store = r.get("store").cloned().unwrap_or(Json::Null);
            let whole = |k: &str| r.get(k).and_then(Json::whole).unwrap_or(0);
            let random = standin::random(whole("seed") as u64);
            let token = Some(text("token")).filter(|t| !t.is_empty());
            let req = standin::Request { body: text("body"), token, now: whole("now"), random: &random };
            let (status, body) = standin::handle(&mut store, &collections, &req);
            format!("{{\"status\":{status},\"body\":{body},\"store\":{}}}", store.write())
        }
        _ => "null".into(),
    }
}

/// Build an app or run a program made of one or more files.
fn build(b: &Bundle, stand_in: bool) -> String {
    let files: Vec<String> = b.files.iter().map(|f| quote(f)).collect();
    let files = files.join(",");
    let errors = |all: &[Issue]| {
        let list: Vec<String> = all
            .iter()
            .map(|i| {
                let (f, line) = b.place(i.line);
                format!("{{\"kind\":{},\"file\":{},\"line\":{line},\"message\":{}}}", quote(i.kind), quote(&b.files[f]), quote(&i.message))
            })
            .collect();
        list.join(",")
    };
    if app::is_app(&b.text) {
        let runs = b.runs().into_iter().map(|(at, f, line)| (at, b.files[f].clone(), line)).collect();
        return match crate::build_with(&b.text, &app::Options { base: stand_in.then(|| STAND_IN.into()), runs, trying: stand_in, files: false }) {
            Ok(a) => {
                let pages: Vec<String> = a.pages.iter().map(|p| quote(p)).collect();
                let kept: Vec<String> = a
                    .collections
                    .iter()
                    .map(|c| format!("{{\"name\":{},\"item\":{},\"read\":{},\"write\":{}}}", quote(&c.name), quote(&c.item), quote(c.read), quote(c.write)))
                    .collect();
                let key = a.base.map_or("null".into(), |b| quote(&b.key));
                format!(
                    "{{\"ok\":true,\"kind\":\"app\",\"files\":[{files}],\"name\":{},\"pages\":[{}],\"collections\":[{}],\"key\":{key},\"html\":{}}}",
                    quote(&a.name),
                    pages.join(","),
                    kept.join(","),
                    quote(&a.html)
                )
            }
            Err(all) => format!("{{\"ok\":false,\"kind\":\"app\",\"files\":[{files}],\"output\":\"\",\"errors\":[{}]}}", errors(&all)),
        };
    }
    let mut out = String::new();
    let result = run(&b.text, &mut out);
    let failed = result.err().unwrap_or_default();
    format!("{{\"ok\":{},\"kind\":\"program\",\"files\":[{files}],\"output\":{},\"errors\":[{}]}}", failed.is_empty(), quote(&out), errors(&failed))
}

fn run(source: &str, out: &mut String) -> Result<(), Vec<Issue>> {
    crate::run(
        source,
        &mut |line| {
            // Enough to be useful, not enough to freeze the page.
            if out.len() < 200_000 {
                out.push_str(line);
                out.push('\n');
            }
        },
        Some(200_000_000),
    )
}

fn compile(source: &str) -> String {
    if app::is_app(source) {
        return match crate::build(source) {
            Ok(b) => {
                let pages: Vec<String> = b.pages.iter().map(|p| quote(p)).collect();
                format!(
                    "{{\"ok\":true,\"kind\":\"app\",\"name\":{},\"pages\":[{}],\"html\":{}}}",
                    quote(&b.name),
                    pages.join(","),
                    quote(&b.html)
                )
            }
            Err(all) => failed("app", "", &all),
        };
    }
    let mut out = String::new();
    let result = run(source, &mut out);
    match result {
        Ok(()) => format!("{{\"ok\":true,\"kind\":\"program\",\"output\":{}}}", quote(&out)),
        Err(all) => failed("program", &out, &all),
    }
}

fn failed(kind: &str, output: &str, all: &[Issue]) -> String {
    let errors: Vec<String> = all
        .iter()
        .map(|i| format!("{{\"kind\":{},\"line\":{},\"message\":{}}}", quote(i.kind), i.line, quote(&i.message)))
        .collect();
    format!("{{\"ok\":false,\"kind\":\"{}\",\"output\":{},\"errors\":[{}]}}", kind, quote(output), errors.join(","))
}
