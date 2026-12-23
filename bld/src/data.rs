// The data server inside `bld dev`.
//
// While an app is being built it needs somewhere to keep shared data, before
// any real server exists. Under /data/ this gives every app one, with no
// setup: named collections of JSON objects, kept in a file beside the app.
//
//   GET    /data/posts        every post
//   POST   /data/posts        add one (it is given the next id)
//   GET    /data/posts/3      one post
//   PATCH  /data/posts/3      change some of its fields
//   PUT    /data/posts/3      replace it
//   DELETE /data/posts/3      remove it
//
// It is for development on this computer only: there are no accounts and no
// rules about who may change what.

use bld::json::{quote, Json};
use std::fs;
use std::path::Path;

type Answer = (&'static str, String);

fn problem(status: &'static str, message: &str) -> Answer {
    (status, format!("{{\"message\":{}}}", quote(message)))
}

pub fn handle(store: &Path, method: &str, rest: &str, sent: &str) -> Answer {
    let mut parts = rest.trim_end_matches('/').splitn(2, '/');
    let name = parts.next().unwrap_or("");
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return problem("400 Bad Request", "a collection name is made of letters, digits, - and _");
    }
    let id = match parts.next().map(|t| t.parse::<i64>()) {
        None => None,
        Some(Ok(id)) => Some(id),
        Some(Err(_)) => return problem("404 Not Found", "an id is a whole number, such as /data/posts/3"),
    };

    // The whole store is small, so it is read and written in one piece.
    let mut all = fs::read_to_string(store).ok().and_then(|t| Json::parse(&t)).unwrap_or(Json::Object(vec![]));
    if !matches!(all, Json::Object(_)) {
        return problem("500 Internal Server Error", "the data file is not a JSON object. Fix or delete it");
    }
    let mut items = match all.get(name) {
        Some(Json::List(items)) => items.clone(),
        _ => Vec::new(),
    };
    let at = id.and_then(|id| items.iter().position(|it| it.get("id").and_then(Json::whole) == Some(id)));
    let object = || match Json::parse(sent) {
        Some(o @ Json::Object(_)) => Ok(o),
        _ => Err(problem("400 Bad Request", "send one JSON object, such as {\"text\":\"Hello\"}")),
    };

    let answer = match (method, id, at) {
        ("GET", None, _) => return ("200 OK", Json::List(items).write()),
        ("GET", Some(_), Some(i)) => return ("200 OK", items[i].write()),
        ("POST", None, _) => {
            let mut item = match object() {
                Ok(o) => o,
                Err(e) => return e,
            };
            let next = items.iter().filter_map(|it| it.get("id").and_then(Json::whole)).max().unwrap_or(0) + 1;
            item.set("id", Json::Number(next.to_string()));
            items.push(item.clone());
            ("201 Created", item.write())
        }
        ("PATCH" | "PUT", Some(id), Some(i)) => {
            let sent = match object() {
                Ok(o) => o,
                Err(e) => return e,
            };
            if method == "PUT" {
                items[i] = Json::Object(vec![]);
            }
            if let Json::Object(fields) = sent {
                for (key, value) in fields {
                    items[i].set(&key, value);
                }
            }
            // An item keeps the id it was given, whatever was sent.
            items[i].set("id", Json::Number(id.to_string()));
            ("200 OK", items[i].write())
        }
        ("DELETE", Some(_), Some(i)) => {
            items.remove(i);
            ("200 OK", "{}".to_string())
        }
        (_, Some(id), None) => return problem("404 Not Found", &format!("there is nothing in {} with id {}", name, id)),
        _ => return problem("405 Method Not Allowed", &format!("{} is not something /data/{} can do", method, rest)),
    };
    all.set(name, Json::List(items));
    match fs::write(store, all.write()) {
        Ok(()) => answer,
        Err(e) => problem("500 Internal Server Error", &format!("could not save to {}: {}", store.display(), e)),
    }
}
