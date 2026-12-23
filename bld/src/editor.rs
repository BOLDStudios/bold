// What an editor offers while you type, and what it says about a word. Used
// by the language server and, through WebAssembly, by BOLD Code.

use crate::app::words;

/// A name the app defines: what it is, the name, and the line that defines it.
pub type Name = (&'static str, String, String);

pub struct Offer {
    pub label: String,
    /// The language server protocol's kinds: 2 method, 3 function, 5 field,
    /// 6 variable, 7 type, 12 value, 14 word.
    pub kind: u8,
    pub detail: String,
}

const KINDS: [&str; 11] = ["page", "component", "state", "saved state", "derive", "load", "shared", "collection", "action", "fn", "struct"];

/// Every name in the text of an app or a program.
pub fn names(text: &str) -> Vec<Name> {
    let mut out = Vec::new();
    for line in text.lines().map(str::trim) {
        for kind in KINDS {
            let Some(rest) = line.strip_prefix(kind).and_then(|r| r.strip_prefix(' ')) else { continue };
            let name: String = rest.trim_start().chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            if !name.is_empty() {
                out.push((kind, name, line.trim_end_matches('{').trim_end().to_string()));
            }
        }
    }
    out
}

/// What fits after the text before the cursor on its line.
pub fn offers(before: &str, known: &[Name]) -> Vec<Offer> {
    let one = |label: &str, kind: u8, detail: &str| Offer { label: label.into(), kind, detail: detail.into() };
    let of = |all: &[(&str, &str)], kind: u8| all.iter().map(|(w, d)| one(w, kind, d)).collect::<Vec<_>>();
    let pick = |kinds: &[&str], kind: u8| known.iter().filter(|k| kinds.contains(&k.0)).map(|k| one(&k.1, kind, &k.2)).collect::<Vec<_>>();

    let typed: String = before.chars().rev().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '-').collect();
    let lead = &before[..before.len() - typed.len()];
    let last = lead.trim_end().rsplit(|c: char| !c.is_alphanumeric()).next().unwrap_or("");
    let quotes = before.matches('"').count() - before.matches("\\\"").count();
    let in_text = quotes % 2 == 1 && before.rfind('{').unwrap_or(0) <= before.rfind(['}', '"']).unwrap_or(0);
    let has = |words: &[&str]| words.iter().any(|w| before.contains(w));

    let mut all = Vec::new();
    if in_text {
        if lead.trim_end_matches('"').trim_end().ends_with("icon") {
            all.extend(words::icons().map(|i| one(i, 12, "icon")));
        }
    } else if lead.trim_start().starts_with("//") {
    } else if lead.ends_with('.') {
        if lead.ends_with("account.") {
            all.extend(of(words::ACCOUNT, 5));
        } else {
            all.extend(of(words::METHODS, 2));
        }
    } else if last == "goto" {
        all.extend(pick(&["page"], 7));
        all.push(one("back", 14, "The page before this one"));
    } else if last == "theme" || last == "and" && before.trim_start().starts_with("theme") {
        all.extend(words::themes().map(|t| one(t, 12, "theme")));
    } else if last == "of" && has(&["collection"]) {
        all.extend(pick(&["struct"], 7));
    } else if ["to", "in", "from"].contains(&last) && has(&["add", "change", "remove", "shared"]) {
        all.extend(pick(&["collection"], 7));
    } else if lead.is_empty() {
        all.extend(of(words::TOP, 14));
    } else if lead.trim().is_empty() {
        all.extend(of(words::ELEMENTS, 14));
        all.extend(of(words::CLAUSES, 14));
        all.extend(pick(&["component"], 7));
        all.extend(pick(&["state", "saved state", "action"], 6));
    } else {
        all.extend(of(words::CLAUSES, 14));
        all.extend(pick(&["state", "saved state", "derive", "load", "shared"], 6));
        all.extend(pick(&["action", "fn"], 3));
        all.extend(pick(&["struct"], 7));
    }
    all
}

/// What the word at the cursor means: the text before it, the word, and an
/// explanation in Markdown.
pub fn explain(before: &str, after: &str, known: &[Name]) -> Option<(String, String, String)> {
    let part = |c: &char| c.is_alphanumeric() || *c == '_';
    let left = before.chars().rev().take_while(part).map(char::len_utf8).sum::<usize>();
    let lead = &before[..before.len() - left];
    let word: String = before[lead.len()..].chars().chain(after.chars().take_while(part)).collect();
    if word.is_empty() {
        return None;
    }
    let find = |all: &[(&str, &str)]| all.iter().find(|w| w.0 == word).map(|w| w.1.to_string());
    let own = known.iter().find(|k| k.1 == word).map(|k| format!("```bold\n{}\n```", k.2));
    let says = if lead.ends_with("account.") {
        find(words::ACCOUNT)
    } else if lead.ends_with('.') {
        find(words::METHODS)
    } else if lead.trim().is_empty() {
        (if lead.is_empty() { find(words::TOP) } else { None }).or_else(|| find(words::ELEMENTS)).or_else(|| find(words::TOP)).or(own).or_else(|| find(words::CLAUSES))
    } else {
        own.or_else(|| find(words::CLAUSES))
    };
    says.map(|s| (lead.to_string(), word, s))
}
