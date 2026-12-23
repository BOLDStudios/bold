// bld dev: a local server that rebuilds an app every time its file is saved,
// with a stand-in for BOLD Base (see standin.rs) and a small data server under
// /data/ (see data.rs), so an app has somewhere to keep accounts and shared
// data while it is being built. Only this computer can reach it.

use bld::app::Options;
use bld::json::{quote, Json};
use bld::standin;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Watches for a version other than the one this page was built from, so a
/// save that lands while the page is loading is never missed.
fn reload(version: &str) -> String {
    format!("<script>(()=>{{setInterval(async()=>{{try{{const v=await(await fetch('/__version')).text();if(v!=='{}')location.reload()}}catch{{}}}},300)}})()</script>", version)
}

/// Where a built page finds the stand-in.
const BASE: &str = "/__base";

pub fn serve(file: &Path, port: u16, live: bool) -> ! {
    let listener = TcpListener::bind(("127.0.0.1", port)).unwrap_or_else(|e| {
        eprintln!("error cannot use port {}: {}. Try another: bld dev {} {}", port, e, file.display(), port.wrapping_add(1));
        std::process::exit(1)
    });
    println!("{} is live at http://localhost:{}  (Ctrl+C to stop)", file.display(), port);
    if live {
        println!("--live: accounts and shared data are the real ones in BOLD Base");
    }
    loop {
        if let Ok((stream, _)) = listener.accept() {
            let _ = answer(stream, file, live);
        }
    }
}

fn answer(mut stream: TcpStream, file: &Path, live: bool) -> std::io::Result<()> {
    stream.set_read_timeout(Some(std::time::Duration::from_secs(2)))?;
    let mut first = String::new();
    let mut reader = BufReader::new(stream.try_clone()?);
    reader.read_line(&mut first)?;
    // Read the headers so the browser never sees its request cut off.
    let (mut line, mut length, mut token) = (String::new(), 0usize, None);
    while reader.read_line(&mut line)? > 2 {
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                length = value.trim().parse().unwrap_or(0);
            }
            if name.eq_ignore_ascii_case("authorization") {
                token = value.trim().strip_prefix("Bearer ").map(String::from);
            }
        }
        line.clear();
    }
    let mut words = first.split_whitespace();
    let (method, path) = (words.next().unwrap_or("GET"), words.next().unwrap_or("/"));
    let path = path.split('?').next().unwrap_or("/");
    let (status, kind, body) = if path == BASE && method == "POST" {
        if length > 1 << 20 {
            ("413 Payload Too Large", "application/json", "{\"error\":{\"code\":\"bad_request\",\"message\":\"Body must be a JSON object under 1 MB\"}}".to_string())
        } else {
            let mut sent = vec![0; length];
            reader.read_exact(&mut sent)?;
            let (status, body) = stand_in(file, &String::from_utf8_lossy(&sent), token.as_deref());
            (status, "application/json", body)
        }
    } else if let Some(rest) = path.strip_prefix("/data/") {
        if length > 1 << 20 {
            ("413 Payload Too Large", "application/json", "{\"message\":\"that is more than the data server keeps in one item\"}".to_string())
        } else {
            let mut sent = vec![0; length];
            reader.read_exact(&mut sent)?;
            let (status, body) = crate::data::handle(&file.with_extension("data.json"), method, rest, &String::from_utf8_lossy(&sent));
            (status, "application/json", body)
        }
    } else {
        match path {
            "/__version" => ("200 OK", "text/plain", version(file)),
            "/" | "/index.html" => ("200 OK", "text/html; charset=utf-8", page(file, live)),
            "/favicon.ico" => ("204 No Content", "image/x-icon", String::new()),
            _ => ("404 Not Found", "text/plain", "not found".into()),
        }
    };
    write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{}",
        status,
        kind,
        body.len(),
        body
    )?;
    stream.flush()
}

/// Changes whenever the app, or a file it imports, is saved.
fn version(file: &Path) -> String {
    let files = match crate::gather(file) {
        Ok(b) | Err((b, _)) => b.files,
    };
    let stamps = files.iter().map(|f| {
        let saved = fs::metadata(f).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok());
        saved.map_or(0, |d| d.as_nanos())
    });
    format!("{}-{}", files.len(), stamps.fold(0u128, |a, b| a.wrapping_mul(31).wrapping_add(b)))
}

/// Answer for BOLD Base from a file next to the app.
fn stand_in(file: &Path, body: &str, token: Option<&str>) -> (&'static str, String) {
    let kept = file.with_extension("base.json");
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let read = |path: &Path| fs::read_to_string(path).ok().and_then(|t| Json::parse(&t));
    // The first time, an app may bring sample data: app.sample.json.
    let mut store = read(&kept)
        .or_else(|| read(&file.with_extension("sample.json")).map(|s| standin::fresh(&s, since.as_millis() as i64)))
        .unwrap_or(Json::Null);
    let options = Options { base: Some(BASE.into()), ..Options::default() };
    let collections = crate::gather(file).ok().and_then(|b| bld::build_with(&b.text, &options).ok()).map_or(vec![], |b| b.collections);
    let random = standin::random(since.as_nanos() as u64 ^ (std::process::id() as u64) << 32);
    let req = standin::Request { body, token, now: since.as_millis() as i64, random: &random };
    let before = store.write();
    let (status, answer) = standin::handle(&mut store, &collections, &req);
    let after = store.write();
    if after != before {
        if let Err(e) = fs::write(&kept, after) {
            return ("500 Internal Server Error", format!("{{\"error\":{{\"code\":\"unavailable\",\"message\":{}}}}}", quote(&format!("could not save to {}: {}", kept.display(), e))));
        }
    }
    let status = match status {
        200 => "200 OK",
        401 => "401 Unauthorized",
        404 => "404 Not Found",
        409 => "409 Conflict",
        _ => "400 Bad Request",
    };
    (status, answer)
}

fn page(file: &Path, live: bool) -> String {
    // Taken before reading: if the file changes in between, the page reloads.
    let reload = reload(&version(file));
    let source = match crate::gather(file) {
        Ok(b) => b,
        Err((b, gaps)) => {
            let lines: Vec<String> = gaps.iter().map(|(f, l, m)| format!("{}, line {}: {}", b.files[*f], l, m)).collect();
            return problems(&lines, &reload);
        }
    };
    let options = Options { base: if live { None } else { Some(BASE.into()) }, runs: crate::runs(&source), trying: true, files: false };
    match bld::build_with(&source.text, &options) {
        Ok(b) => {
            println!("built \"{}\"", b.name);
            b.html.replace("</body>", &format!("{}</body>", reload))
        }
        Err(all) => {
            let place = |i: &bld::Issue| {
                let (at, line) = source.place(i.line);
                if at == 0 { format!("line {}: {}", line, i.message) } else { format!("{}, line {}: {}", source.files[at], line, i.message) }
            };
            let lines: Vec<String> = all.iter().map(place).collect();
            lines.iter().for_each(|l| println!("{}", l));
            problems(&lines, &reload)
        }
    }
}

fn problems(lines: &[String], reload: &str) -> String {
    let items: String = lines
        .iter()
        .map(|l| format!("<li>{}</li>", l.replace('&', "&amp;").replace('<', "&lt;")))
        .collect();
    format!("<!DOCTYPE html><meta charset=\"utf-8\"><title>Fix to continue</title><body style=\"font:16px/1.7 system-ui;background:#0a0a0f;color:#eceaf2;padding:8vh 8vw\"><h1 style=\"color:#fb7185;font-size:22px\">Fix to continue</h1><ul style=\"margin:20px 0 0 20px\">{}</ul>{}", items, reload)
}
