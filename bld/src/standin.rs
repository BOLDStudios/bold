// A stand-in for BOLD Base, for trying an app before it is published.
//
// `bld dev` answers /base with this, so an app with accounts and shared data
// works on your own computer with no database, no key and no risk to real
// data. It speaks the same requests as BOLD Base and follows the same rules
// about who may read and change what (see bold-web/test/base.mjs, which runs
// one set of checks against this and against BOLD Base itself).
//
// It is for development only: passwords are kept simply, email is not sent,
// and everything is stored in one file next to the app.

use crate::app::Coll;
use crate::json::{quote, Json};

pub struct Request<'a> {
    pub body: &'a str,
    /// From the Authorization header.
    pub token: Option<&'a str>,
    /// Milliseconds since 1970.
    pub now: i64,
    /// Fresh random hexadecimal digits, at least 160 of them.
    pub random: &'a str,
}

type Answer = Result<Json, (u16, &'static str, String)>;

const DAY: i64 = 24 * 60 * 60 * 1000;

fn no<T>(status: u16, code: &'static str, message: &str) -> Result<T, (u16, &'static str, String)> {
    Err((status, code, message.to_string()))
}

fn s(text: &str) -> Json {
    Json::Text(text.to_string())
}

fn n(v: i64) -> Json {
    Json::Number(v.to_string())
}

fn object(fields: Vec<(&str, Json)>) -> Json {
    Json::Object(fields.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn text<'a>(from: &'a Json, key: &str) -> &'a str {
    from.get(key).and_then(Json::text).unwrap_or("")
}

fn list<'a>(from: &'a Json, key: &str) -> &'a [Json] {
    match from.get(key) {
        Some(Json::List(all)) => all,
        _ => &[],
    }
}

fn id(hex: &str) -> String {
    format!("{}-{}-4{}-a{}-{}", &hex[..8], &hex[8..12], &hex[13..16], &hex[17..20], &hex[20..32])
}

/// 2026-12-23T10:45:00.123Z
pub fn stamp(ms: i64) -> String {
    let (days, rest) = (ms.div_euclid(DAY), ms.rem_euclid(DAY));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (day, month) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let year = yoe + era * 400 + (month <= 2) as i64;
    let t = rest / 1000;
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z", t / 3600, t / 60 % 60, t % 60, rest % 1000)
}

/// The other way round, for a time written by `stamp`.
fn unstamp(s: &str) -> Option<i64> {
    let part = |a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok();
    let (year, month, day) = (part(0, 4)?, part(5, 7)?, part(8, 10)?);
    let y = year - (month <= 2) as i64;
    let (era, yoe) = (y.div_euclid(400), y.rem_euclid(400));
    let doy = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    Some(days * DAY + (part(11, 13)? * 3600 + part(14, 16)? * 60 + part(17, 19)?) * 1000 + part(20, 23)?)
}

/// Sample data, moved in time so the newest of it is a few minutes old.
pub fn fresh(sample: &Json, now: i64) -> Json {
    fn times(j: &Json, found: &mut dyn FnMut(i64)) {
        match j {
            Json::List(all) => all.iter().for_each(|x| times(x, found)),
            Json::Object(all) => all.iter().for_each(|(k, v)| match (k.as_str(), v) {
                ("created" | "changed", Json::Text(t)) => unstamp(t).into_iter().for_each(&mut *found),
                _ => times(v, found),
            }),
            _ => {}
        }
    }
    fn moved(j: &Json, by: i64) -> Json {
        match j {
            Json::List(all) => Json::List(all.iter().map(|x| moved(x, by)).collect()),
            Json::Object(all) => Json::Object(
                all.iter()
                    .map(|(k, v)| match (k.as_str(), v) {
                        ("created" | "changed", Json::Text(t)) if unstamp(t).is_some() => (k.clone(), Json::Text(stamp(unstamp(t).unwrap_or(0) + by))),
                        _ => (k.clone(), moved(v, by)),
                    })
                    .collect(),
            ),
            other => other.clone(),
        }
    }
    let mut newest = None;
    times(sample, &mut |t| newest = newest.max(Some(t)));
    newest.map_or_else(|| sample.clone(), |t| moved(sample, now - 4 * 60_000 - t))
}

/// Enough to keep a password from being read in the file at a glance. Real
/// accounts live in BOLD Base, which uses bcrypt.
fn scramble(salt: &str, word: &str) -> String {
    let mut h: [u64; 2] = [0xcbf2_9ce4_8422_2325, 0x9e37_79b9_7f4a_7c15];
    for round in 0..2000u64 {
        for b in salt.bytes().chain(word.bytes()) {
            h[0] = (h[0] ^ b as u64).wrapping_mul(0x0100_0000_01b3).rotate_left(23) ^ h[1];
            h[1] = (h[1] ^ round).wrapping_mul(0xff51_afd7_ed55_8ccd).rotate_left(31).wrapping_add(h[0]);
        }
    }
    format!("{:016x}{:016x}", h[0], h[1])
}

/// Answer one request. `store` is everything kept so far and is changed in place.
pub fn handle(store: &mut Json, collections: &[Coll], req: &Request) -> (u16, String) {
    let body = Json::parse(req.body).unwrap_or(Json::Null);
    let args = body.get("args").cloned().unwrap_or(Json::Null);
    if !matches!(store, Json::Object(_)) {
        *store = Json::Object(vec![]);
    }
    match answer(store, collections, req, text(&body, "op"), &args) {
        Ok(j) => (200, j.write()),
        Err((status, code, message)) => (status, format!("{{\"error\":{{\"code\":{},\"message\":{}}}}}", quote(code), quote(&message))),
    }
}

fn answer(store: &mut Json, collections: &[Coll], req: &Request, op: &str, args: &Json) -> Answer {
    let mut users = list(store, "users").to_vec();
    let mut sessions = list(store, "sessions").to_vec();
    let mut records = list(store, "records").to_vec();
    let session = sessions.iter().position(|x| Some(text(x, "access")) == req.token && x.get("ends").and_then(Json::whole).unwrap_or(0) > req.now);
    let me = session.and_then(|i| users.iter().position(|u| text(u, "id") == text(&sessions[i], "user")));
    let my_id = me.map(|i| text(&users[i], "id").to_string()).unwrap_or_default();
    let result = match op {
        "auth.signup" => {
            let email = text(args, "email").trim().to_lowercase();
            let shape = email.split_once('@').is_some_and(|(a, b)| !a.is_empty() && b.contains('.') && !b.starts_with('.') && !b.ends_with('.'));
            if !shape || email.contains(char::is_whitespace) {
                return no(400, "invalid_email", "Enter a valid email address");
            }
            if text(args, "password").chars().count() < 8 {
                return no(400, "weak_password", "Password must be at least 8 characters");
            }
            if users.iter().any(|u| text(u, "email") == email) {
                return no(409, "email_taken", "An account with that email already exists. Sign in instead.");
            }
            let salt = &req.random[..16];
            let name = text(args, "display_name").trim();
            users.push(object(vec![
                ("id", s(&id(&req.random[16..48]))),
                ("email", s(&email)),
                ("name", if name.is_empty() { Json::Null } else { s(name) }),
                ("photo", Json::Null),
                ("salt", s(salt)),
                ("word", s(&scramble(salt, text(args, "password")))),
                ("created", s(&stamp(req.now))),
            ]));
            Ok(open(&mut sessions, users.last().expect("just added"), req))
        }
        "auth.signin" => {
            let email = text(args, "email").trim().to_lowercase();
            match users.iter().find(|u| text(u, "email") == email && scramble(text(u, "salt"), text(args, "password")) == text(u, "word")) {
                Some(u) => Ok(open(&mut sessions, u, req)),
                None => return no(401, "invalid_credentials", "Email or password is incorrect. After several attempts sign-in pauses for 15 minutes."),
            }
        }
        "auth.refresh" => {
            let Some(at) = sessions.iter().position(|x| text(x, "refresh") == text(args, "refresh_token") && !text(x, "refresh").is_empty()) else {
                return no(401, "invalid_token", "Session expired");
            };
            let user = text(&sessions[at], "user").to_string();
            // A refresh token works once. Using it again means somebody else
            // has it, so everyone is signed out, them included.
            if sessions[at].get("used").is_some() {
                sessions.retain(|x| text(x, "user") != user);
                store.set("sessions", Json::List(sessions));
                return no(401, "invalid_token", "Session expired");
            }
            sessions[at].set("used", Json::Bool(true));
            sessions[at].set("ends", n(0));
            match users.iter().find(|u| text(u, "id") == user) {
                Some(u) => Ok(open(&mut sessions, u, req)),
                None => return no(401, "invalid_token", "Session expired"),
            }
        }
        "auth.signout" => {
            if let Some(i) = session {
                sessions.remove(i);
            }
            Ok(object(vec![("ok", Json::Bool(true))]))
        }
        "auth.reset_request" => Ok(object(vec![("ok", Json::Bool(true))])),
        "auth.user" | "auth.update" | "auth.password" => {
            let Some(i) = me else { return no(401, "unauthenticated", "Sign in required") };
            if op == "auth.password" {
                if scramble(text(&users[i], "salt"), text(args, "current_password")) != text(&users[i], "word") {
                    return no(401, "invalid_credentials", "Current password is incorrect");
                }
                if text(args, "new_password").chars().count() < 8 {
                    return no(400, "weak_password", "Password is too short");
                }
                let word = scramble(text(&users[i], "salt"), text(args, "new_password"));
                users[i].set("word", s(&word));
                // Every other device has to sign in again.
                sessions.retain(|x| text(x, "user") != my_id || Some(text(x, "access")) == req.token);
                Ok(object(vec![("ok", Json::Bool(true))]))
            } else {
                if args.get("display_name").is_some() && op == "auth.update" {
                    let name = text(args, "display_name").trim();
                    users[i].set("name", if name.is_empty() { Json::Null } else { s(name) });
                }
                Ok(object(vec![("user", person(&users[i]))]))
            }
        }
        "data.list" | "data.get" | "data.insert" | "data.update" | "data.delete" => {
            let Some(c) = collections.iter().find(|c| c.name == text(args, "collection")) else {
                return no(404, "not_found", "Unknown collection");
            };
            data(&mut records, c, req, op, args, me.is_some(), &my_id)
        }
        _ => return no(400, "unknown_op", "The stand-in for BOLD Base does not do this. Try it on a real database"),
    }?;
    sessions.retain(|x| x.get("until").and_then(Json::whole).unwrap_or(0) > req.now);
    store.set("users", Json::List(users));
    store.set("sessions", Json::List(sessions));
    store.set("records", Json::List(records));
    Ok(result)
}

fn person(u: &Json) -> Json {
    let get = |k: &str| u.get(k).cloned().unwrap_or(Json::Null);
    object(vec![
        ("id", get("id")),
        ("email", get("email")),
        ("email_confirmed", Json::Bool(false)),
        ("display_name", get("name")),
        ("avatar_url", get("photo")),
        ("role", s("member")),
        ("created_at", get("created")),
    ])
}

fn open(sessions: &mut Vec<Json>, u: &Json, req: &Request) -> Json {
    let (access, refresh) = (format!("bbs_{0}{0}", &req.random[48..80]), format!("bbr_{0}{0}", &req.random[80..112]));
    sessions.push(object(vec![
        ("user", s(text(u, "id"))),
        ("access", s(&access)),
        ("refresh", s(&refresh)),
        ("ends", n(req.now + DAY)),
        ("until", n(req.now + 60 * DAY)),
    ]));
    object(vec![
        ("user", person(u)),
        (
            "session",
            object(vec![
                ("access_token", s(&access)),
                ("refresh_token", s(&refresh)),
                ("expires_at", s(&stamp(req.now + DAY))),
                ("refresh_expires_at", s(&stamp(req.now + 60 * DAY))),
            ]),
        ),
    ])
}

fn shown(r: &Json) -> Json {
    let get = |k: &str| r.get(k).cloned().unwrap_or(Json::Null);
    object(vec![
        ("id", get("id")),
        ("collection", get("collection")),
        ("data", get("data")),
        ("status", s("published")),
        ("owner_id", get("owner")),
        ("created_at", get("created")),
        ("updated_at", get("changed")),
    ])
}

/// Only the fields the collection has, and none of them too long.
fn check(c: &Coll, data: &Json) -> Result<(), (u16, &'static str, String)> {
    let Json::Object(fields) = data else { return no(400, "invalid_input", "data must be an object") };
    for (k, v) in fields {
        if !c.fields.iter().any(|f| f.0 == *k) {
            return no(400, "invalid_input", &format!("field not allowed: {k}"));
        }
        if v.text().is_some_and(|t| t.chars().count() > c.longest()) {
            return no(400, "invalid_input", &format!("field too long: {k}"));
        }
    }
    Ok(())
}

fn data(records: &mut Vec<Json>, c: &Coll, req: &Request, op: &str, args: &Json, signed_in: bool, me: &str) -> Answer {
    let sent = args.get("data").cloned().unwrap_or(Json::Null);
    if op == "data.insert" {
        if c.write == "members" && !signed_in {
            return no(401, "unauthenticated", "Sign in required");
        }
        check(c, &sent)?;
        let now = s(&stamp(req.now));
        records.push(object(vec![
            ("id", s(&id(&req.random[112..144]))),
            ("collection", s(&c.name)),
            ("owner", if signed_in { s(me) } else { Json::Null }),
            ("data", sent),
            ("created", now.clone()),
            ("changed", now),
        ]));
        return Ok(object(vec![("record", shown(records.last().expect("just added")))]));
    }
    let owns = |r: &Json| signed_in && text(r, "owner") == me;
    let may_read = |r: &Json| owns(r) || c.read == "public" || c.read == "members" && signed_in;
    if op != "data.list" {
        let at = records.iter().position(|r| text(r, "id") == text(args, "id") && text(r, "collection") == c.name);
        // Something you may not see answers the same as something that is not there.
        let Some(i) = at.filter(|i| if op == "data.get" { may_read(&records[*i]) } else { owns(&records[*i]) }) else {
            return no(404, "not_found", "Not found");
        };
        if op == "data.delete" {
            records.remove(i);
            return Ok(object(vec![("ok", Json::Bool(true))]));
        }
        if op == "data.update" {
            let mut all = records[i].get("data").cloned().unwrap_or(Json::Object(vec![]));
            let Json::Object(fields) = &sent else { return no(400, "invalid_input", "data must be an object") };
            for (k, v) in fields {
                all.set(k, v.clone());
            }
            check(c, &all)?;
            records[i].set("data", all);
            records[i].set("changed", s(&stamp(req.now)));
        }
        return Ok(object(vec![("record", shown(&records[i]))]));
    }
    if c.read != "public" && !signed_in {
        return no(401, "unauthenticated", "Sign in required");
    }
    let whole = |k: &str, or: i64, low: i64, high: i64| args.get(k).and_then(Json::whole).unwrap_or(or).clamp(low, high);
    let (limit, offset) = (whole("limit", 50, 1, 200), whole("offset", 0, 0, 100_000));
    let only: &[(String, Json)] = if let Some(Json::Object(w)) = args.get("where") { w } else { &[] };
    let mine = matches!(args.get("mine"), Some(Json::Bool(true)));
    let mut found: Vec<&Json> = records
        .iter()
        .filter(|r| text(r, "collection") == c.name && may_read(r) && (!mine || owns(r)))
        .filter(|r| only.iter().all(|(k, v)| r.get("data").and_then(|d| d.get(k)).is_some_and(|x| x.write() == v.write())))
        .collect();
    // They are kept oldest first.
    if text(args, "order") != "created_at.asc" {
        found.reverse();
    }
    let total = found.len();
    let page: Vec<Json> = found.into_iter().skip(offset as usize).take(limit as usize).map(shown).collect();
    let total = if page.is_empty() { 0 } else { total };
    Ok(object(vec![("records", Json::List(page)), ("total", n(total as i64)), ("limit", n(limit)), ("offset", n(offset))]))
}

/// Digits that are different every time, from what the caller can offer.
pub fn random(seed: u64) -> String {
    let mut x = seed ^ 0x9e37_79b9_7f4a_7c15;
    let mut out = String::new();
    while out.len() < 160 {
        x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = x;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        out.push_str(&format!("{:016x}", z ^ (z >> 31)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_read_back_as_they_were_written() {
        for ms in [0, 951_782_400_000, 1_709_164_799_999, 1_798_019_100_123, 4_102_444_800_000] {
            assert_eq!(unstamp(&stamp(ms)), Some(ms));
        }
        let old = Json::parse("{\"records\":[{\"created\":\"2026-01-01T00:00:00.000Z\",\"data\":{\"text\":\"a\"}},{\"created\":\"2025-12-31T23:00:00.000Z\"}]}").unwrap();
        let new = fresh(&old, 1_798_019_100_000).write();
        assert!(new.contains(&stamp(1_798_019_100_000 - 240_000)) && new.contains(&stamp(1_798_019_100_000 - 240_000 - 3_600_000)), "{new}");
    }
}
