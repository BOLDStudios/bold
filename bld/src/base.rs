// bld base: the collections an app keeps in BOLD Base, and setting them up.
//
// An app describes its collections in its own source: what they hold, and who
// may read and add to them. `bld base app.bold` shows that, and
// `bld base push app.bold` makes the database match it. The push needs the
// SECRET key of the database, which is read from BOLD_BASE_SECRET and is never
// written into the app, onto the command line, or to the screen. With --site,
// it also says where the app lives, so the links in its emails lead there.

use bld::app::Options;
use bld::json::{quote, Json};
use std::io::Write;
use std::process::{Command, Stdio};

pub fn command(file: &str, push: bool, site: Option<&str>) {
    let source = crate::open(file);
    let options = Options { base: Some("dev".into()), ..Options::default() };
    let app = bld::build_with(&source.text, &options).unwrap_or_else(|e| crate::report(&source, &e));
    if app.collections.is_empty() {
        crate::fail(&format!("{} has no collections. Add one, such as: collection posts of Post", file));
    }
    for c in &app.collections {
        println!("{:<20} {:<16} read: {:<8} write: {}", c.name, c.item, who(c.read), who(c.write));
    }
    if !push {
        println!("\nTo set these up: BOLD_BASE_SECRET=bb_sk_... bld base push {} --site https://your.site", file);
        return;
    }
    let secret = std::env::var("BOLD_BASE_SECRET").unwrap_or_default();
    if !secret.starts_with("bb_sk_") || !secret.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        crate::fail("set BOLD_BASE_SECRET to the secret key of the database (bb_sk_...), from the Keys tab at boldstudios.io/base");
    }
    // The address the app itself uses, unless told otherwise.
    let real = bld::build(&source.text).ok().and_then(|b| b.base).map(|b| b.address);
    let address = std::env::var("BOLD_BASE_URL").ok().or(real).unwrap_or(bld::app::BASE_GATEWAY.into());
    let safe = address.starts_with("https://") || address.starts_with("http://localhost") || address.starts_with("http://127.0.0.1");
    if !safe || address.contains(['"', '\n', '\\']) {
        crate::fail("the address of the database must start with https://");
    }
    if let Some(site) = site {
        if !site.starts_with("https://") || site.len() < 12 || site.contains(char::is_whitespace) {
            crate::fail("the site is the address people open, such as: --site https://social.example.com");
        }
    }
    println!();
    for c in &app.collections {
        match send(&address, &secret, &c.setup()) {
            Ok(a) if a.get("collection").is_some() => println!("ok    {} is set up", c.name),
            Ok(_) => crate::fail("the database gave an answer this version of bld does not know"),
            Err(why) => crate::fail(&format!("{} was not set up: {}", c.name, why)),
        }
    }
    match site.map(|s| (s, lead(&address, &secret, s))) {
        Some((s, Ok(()))) => println!("ok    links in emails lead to {s}"),
        Some((_, Err(why))) => crate::fail(&format!("the site was not set: {why}")),
        None => println!("\nLinks in emails, such as a new password, need the address of the app. Add it once: --site https://your.site"),
    }
}

/// Lets the links in emails lead to this site, beside any that are there.
fn lead(address: &str, secret: &str, site: &str) -> Result<(), String> {
    let now = send(address, secret, "{\"op\":\"admin.settings.get\",\"args\":{}}")?;
    let settings = now.get("settings");
    let first = settings.and_then(|s| s.get("site_url")).and_then(Json::text).unwrap_or("");
    let mut others = match settings.and_then(|s| s.get("redirect_urls")) {
        Some(Json::List(all)) => all.clone(),
        _ => vec![],
    };
    let set = if first == site || others.iter().any(|o| o.text() == Some(site)) {
        return Ok(());
    } else if first.is_empty() {
        format!("\"site_url\":{}", quote(site))
    } else {
        others.push(Json::Text(site.into()));
        format!("\"redirect_urls\":{}", Json::List(others).write())
    };
    send(address, secret, &format!("{{\"op\":\"admin.settings.set\",\"args\":{{\"settings\":{{{set}}}}}}}")).map(|_| ())
}

fn who(policy: &str) -> &str {
    if policy == "public" { "everyone" } else { policy }
}

/// curl does the sending. It reads the key and the request from its input, so
/// neither shows up in the list of running programs.
fn send(address: &str, secret: &str, body: &str) -> Result<Json, String> {
    let config = format!(
        "url = \"{address}\"\nheader = \"Content-Type: application/json\"\nheader = \"x-bold-key: {secret}\"\ndata = {}\n",
        quote(body)
    );
    let mut curl = Command::new("curl")
        .args(["--silent", "--show-error", "--max-time", "30", "--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("curl is needed to reach the database, and it did not start: {e}"))?;
    curl.stdin.take().expect("piped").write_all(config.as_bytes()).map_err(|e| e.to_string())?;
    let out = curl.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    let answer = String::from_utf8_lossy(&out.stdout);
    let answer = Json::parse(&answer).ok_or("the database gave an answer that is not JSON")?;
    match answer.get("error") {
        Some(e) => Err(e.get("message").and_then(Json::text).unwrap_or("it was refused").to_string()),
        None => Ok(answer),
    }
}
