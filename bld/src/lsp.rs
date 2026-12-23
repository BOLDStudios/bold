// bld lsp: the BOLD language server.
//
// An editor starts this and talks to it over stdin and stdout using the
// Language Server Protocol. It reports every problem in a .bold file, and in
// the files it imports, while you type. It completes words, explains the one
// under the pointer, and formats the file on request. Any editor that speaks the
// protocol can use it: VS Code, Neovim, Zed, Helix and others.

use bld::json::{quote, Json};
use bld::bundle::{self, Bundle};
use bld::editor;
use bld::Issue;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::io::{self, BufRead, Write};

pub fn serve() -> ! {
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let mut open: HashMap<String, String> = HashMap::new();
    // The files with problems on show, so they can be cleared.
    let mut shown: Shown = BTreeMap::new();
    let mut asked_to_stop = false;
    loop {
        let Some(text) = read_message(&mut input) else {
            // The editor went away.
            std::process::exit(if asked_to_stop { 0 } else { 1 })
        };
        let Some(msg) = Json::parse(&text) else { continue };
        let method = msg.get("method").and_then(Json::text).unwrap_or("");
        let id = msg.get("id");
        let doc = msg.get("params").and_then(|p| p.get("textDocument"));
        let uri = doc.and_then(|d| d.get("uri")).and_then(Json::text);
        match (method, uri) {
            ("initialize", _) => answer(
                id,
                &format!(
                    "{{\"capabilities\":{{\"textDocumentSync\":1,\"documentFormattingProvider\":true,\"hoverProvider\":true,\"completionProvider\":{{\"triggerCharacters\":[\".\",\"\\\"\",\" \"]}}}},\"serverInfo\":{{\"name\":\"bld\",\"version\":\"{}\"}}}}",
                    env!("CARGO_PKG_VERSION")
                ),
            ),
            ("textDocument/didOpen", Some(uri)) => {
                let text = doc.and_then(|d| d.get("text")).and_then(Json::text).unwrap_or("");
                open.insert(uri.to_string(), text.to_string());
                report(uri, &open, &mut shown);
            }
            ("textDocument/didChange", Some(uri)) => {
                // The whole file arrives each time (textDocumentSync: 1).
                let changes = msg.get("params").and_then(|p| p.get("contentChanges"));
                let last = changes.and_then(|c| match c {
                    Json::List(all) => all.last(),
                    _ => None,
                });
                if let Some(text) = last.and_then(|c| c.get("text")).and_then(Json::text) {
                    open.insert(uri.to_string(), text.to_string());
                    report(uri, &open, &mut shown);
                }
            }
            ("textDocument/didClose", Some(uri)) => {
                open.remove(uri);
                shown.remove(uri);
                publish(uri, &[]);
            }
            ("textDocument/formatting", Some(uri)) => match open.get(uri) {
                Some(text) => answer(id, &formatted(text)),
                None => answer(id, "null"),
            },
            ("textDocument/completion", Some(uri)) => answer(id, &complete(&msg, uri, &open)),
            ("textDocument/hover", Some(uri)) => answer(id, &hover(&msg, uri, &open)),
            ("shutdown", _) => {
                asked_to_stop = true;
                answer(id, "null");
            }
            ("exit", _) => std::process::exit(if asked_to_stop { 0 } else { 1 }),
            // A request this server does not offer still needs an answer.
            (_, _) if id.is_some() && !method.is_empty() => send(&format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":{},\"error\":{{\"code\":-32601,\"message\":\"bld does not offer {}\"}}}}",
                id.map_or("null".into(), Json::write),
                method.replace(['"', '\\'], "")
            )),
            _ => {}
        }
    }
}

/// One message: headers, a blank line, then exactly Content-Length bytes.
fn read_message(input: &mut impl BufRead) -> Option<String> {
    let mut length = None;
    loop {
        let mut line = String::new();
        if input.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let line = line.trim();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                length = value.trim().parse::<usize>().ok();
            }
        }
    }
    // Refuse sizes no real file has rather than try to allocate them.
    let length = length.filter(|n| *n <= 64 << 20)?;
    let mut body = vec![0; length];
    input.read_exact(&mut body).ok()?;
    Some(String::from_utf8_lossy(&body).into_owned())
}

fn send(body: &str) {
    let mut out = io::stdout().lock();
    let _ = write!(out, "Content-Length: {}\r\n\r\n{}", body.len(), body);
    let _ = out.flush();
}

fn answer(id: Option<&Json>, result: &str) {
    if let Some(id) = id {
        send(&format!("{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{}}}", id.write(), result));
    }
}

/// Length in the units editors count columns in.
fn width(s: &str) -> usize {
    s.encode_utf16().count()
}

type Open = HashMap<String, String>;
/// For each open file, the files whose problems it brought up.
type Shown = BTreeMap<String, Vec<String>>;

fn publish(uri: &str, all: &[String]) {
    send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"method\":\"textDocument/publishDiagnostics\",\"params\":{{\"uri\":{},\"diagnostics\":[{}]}}}}",
        quote(uri),
        all.join(",")
    ));
}

/// `file:///home/me/my%20app.bold` as a path.
fn path_of(uri: &str) -> Option<String> {
    let rest = uri.strip_prefix("file://")?;
    let mut bytes = Vec::new();
    let mut chars = rest.bytes();
    while let Some(b) = chars.next() {
        if b != b'%' {
            bytes.push(b);
            continue;
        }
        let hex = [chars.next()?, chars.next()?];
        bytes.push(u8::from_str_radix(std::str::from_utf8(&hex).ok()?, 16).ok()?);
    }
    let path = String::from_utf8(bytes).ok()?;
    // On Windows the path is /c:/Users/...
    let drive = path.len() > 2 && path.as_bytes()[2] == b':';
    Some(if drive { path[1..].to_string() } else { path })
}

fn uri_of(path: &str) -> String {
    let mut out = String::from(if path.starts_with('/') { "file://" } else { "file:///" });
    for b in path.replace('\\', "/").bytes() {
        if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn same(a: &str, b: &str) -> bool {
    a == b || path_of(a).is_some_and(|p| Some(p) == path_of(b))
}

/// The text of a file: what is in the editor, or else what is saved.
fn read(path: &str, open: &Open) -> Result<String, String> {
    match open.iter().find(|(uri, _)| path_of(uri).as_deref() == Some(path)) {
        Some((_, text)) => Ok(text.clone()),
        None => std::fs::read_to_string(path).map_err(|e| format!("cannot read {}: {}", path, e)),
    }
}

/// The app or program a file belongs to. A file that is only part of an app is
/// looked at through the app that imports it.
fn whole(uri: &str, open: &Open) -> Option<Result<Bundle, (Bundle, Vec<bundle::Gap>)>> {
    let text = open.get(uri)?;
    let Some(path) = path_of(uri) else {
        // A file that was never saved cannot import anything.
        return Some(bundle::gather(uri, &mut |p| if p == uri { Ok(text.clone()) } else { Err("save this file before it imports another".into()) }));
    };
    let mut reader = |p: &str| read(p, open);
    if bld::app::is_app(text) || !bundle::is_part(text) && text.contains("fn main") {
        return Some(bundle::gather(&path, &mut reader));
    }
    let mut dir = Path::new(&path).parent();
    for _ in 0..3 {
        let mut near: Vec<PathBuf> = std::fs::read_dir(dir?).ok()?.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "bold")).collect();
        near.sort();
        for candidate in near.iter().filter_map(|p| p.to_str()).filter(|p| *p != path) {
            let found = bundle::gather(candidate, &mut reader);
            let (Ok(b) | Err((b, _))) = &found;
            if b.files.iter().skip(1).any(|f| *f == path) && (bld::app::is_app(&b.text) || b.text.contains("fn main")) {
                return Some(found);
            }
        }
        dir = dir?.parent();
    }
    None
}

fn problems(text: &str) -> Vec<Issue> {
    let options = bld::app::Options { base: Some("dev".into()), ..Default::default() };
    let result = if bld::app::is_app(text) { bld::build_with(text, &options).map(|_| ()) } else { bld::check(text).map(|_| ()) };
    result.err().unwrap_or_default()
}

/// Check a file and tell the editor what is wrong with it, line by line, and
/// with the files it is built together with.
fn report(uri: &str, open: &Open, shown: &mut Shown) {
    let mut by_file: BTreeMap<String, Vec<String>> = BTreeMap::new();
    by_file.insert(uri.to_string(), vec![]);
    let mut note = |file: &str, text: &str, line: usize, message: &str| {
        let lines: Vec<&str> = text.lines().collect();
        let at = line.saturating_sub(1).min(lines.len().saturating_sub(1));
        let line = lines.get(at).copied().unwrap_or("");
        // Underline the words on the line, not the space before them.
        let start = width(line) - width(line.trim_start());
        let end = width(line.trim_end()).max(start + 1);
        // The editor's own name for a file it has open.
        let name = open.keys().find(|k| same(k, &uri_of(file)) || *k == file).cloned().unwrap_or(uri_of(file));
        by_file.entry(name).or_default().push(format!(
            "{{\"range\":{{\"start\":{{\"line\":{at},\"character\":{start}}},\"end\":{{\"line\":{at},\"character\":{end}}}}},\"severity\":1,\"source\":\"bld\",\"message\":{}}}",
            quote(message)
        ));
    };
    let text_of = |path: &str| open.get(path).cloned().or_else(|| read(path, open).ok()).unwrap_or_default();
    match whole(uri, open) {
        None => {}
        Some(Err((b, gaps))) => gaps.iter().for_each(|(f, line, m)| note(&b.files[*f], &text_of(&b.files[*f]), *line, m)),
        Some(Ok(b)) => {
            for issue in problems(&b.text) {
                let (f, line) = b.place(issue.line);
                note(&b.files[f], &text_of(&b.files[f]), line, &issue.message);
            }
        }
    }
    for old in shown.remove(uri).unwrap_or_default() {
        if !by_file.contains_key(&old) {
            by_file.insert(old, vec![]);
        }
    }
    for (file, all) in &by_file {
        publish(file, all);
    }
    shown.insert(uri.to_string(), by_file.into_iter().filter(|f| !f.1.is_empty()).map(|f| f.0).collect());
}

/// The line the cursor is on, up to the cursor, and after it.
fn cursor(msg: &Json, uri: &str, open: &Open) -> Option<(usize, String, String)> {
    let at = msg.get("params")?.get("position")?;
    let (line, column) = (at.get("line")?.whole()? as usize, at.get("character")?.whole()? as usize);
    let text = open.get(uri)?.lines().nth(line).unwrap_or("");
    let units: Vec<u16> = text.encode_utf16().collect();
    let column = column.min(units.len());
    Some((line, String::from_utf16_lossy(&units[..column]), String::from_utf16_lossy(&units[column..])))
}

/// What the file that is open can use, from every file of its app.
fn names(uri: &str, open: &Open) -> Vec<editor::Name> {
    match whole(uri, open) {
        Some(Ok(b)) | Some(Err((b, _))) => editor::names(&b.text),
        None => editor::names(open.get(uri).map_or("", |t| t)),
    }
}

fn complete(msg: &Json, uri: &str, open: &Open) -> String {
    let Some((_, before, _)) = cursor(msg, uri, open) else { return "null".into() };
    let all: Vec<String> = editor::offers(&before, &names(uri, open))
        .iter()
        .map(|o| format!("{{\"label\":{},\"kind\":{},\"detail\":{}}}", quote(&o.label), o.kind, quote(&o.detail)))
        .collect();
    format!("[{}]", all.join(","))
}

fn hover(msg: &Json, uri: &str, open: &Open) -> String {
    let Some((line, before, after)) = cursor(msg, uri, open) else { return "null".into() };
    let Some((lead, word, says)) = editor::explain(&before, &after, &names(uri, open)) else { return "null".into() };
    let start = width(&lead);
    format!(
        "{{\"contents\":{{\"kind\":\"markdown\",\"value\":{}}},\"range\":{{\"start\":{{\"line\":{line},\"character\":{start}}},\"end\":{{\"line\":{line},\"character\":{}}}}}}}",
        quote(&says),
        start + width(&word)
    )
}

/// The edits that format a file: none, or one that replaces all of it.
fn formatted(text: &str) -> String {
    let tidy = bld::format::format(text);
    if tidy == text {
        return "[]".into();
    }
    let last = text.split('\n').count() - 1;
    let end = width(text.rsplit('\n').next().unwrap_or(""));
    format!(
        "[{{\"range\":{{\"start\":{{\"line\":0,\"character\":0}},\"end\":{{\"line\":{last},\"character\":{end}}}}},\"newText\":{}}}]",
        quote(&tidy)
    )
}
