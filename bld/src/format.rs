// bld fmt: tidies indentation without touching anything else on a line.

use crate::app::{balance, chunk_end, is_app, starts_core};
use crate::bundle::is_part;

pub fn format(source: &str) -> String {
    // With a bracket missing there is no telling what is inside what, and a
    // guess could undo the indentation somebody just typed. So it waits.
    let mut open = 0;
    let closed = source.lines().all(|l| {
        open += balance(l);
        open >= 0
    });
    if !closed || open != 0 {
        return source.to_string();
    }
    if is_app(source) || is_part(source) {
        return format_app(source);
    }
    let mut out = String::new();
    block(&source.lines().collect::<Vec<_>>(), 0, &mut out);
    out
}

/// Four spaces for every bracket that is still open.
fn block(lines: &[&str], base: usize, out: &mut String) {
    let mut depth: i64 = 0;
    for raw in lines {
        let line = raw.trim();
        if !line.is_empty() {
            let closing = line.starts_with(['}', ']', ')']) as i64;
            out.push_str(&" ".repeat(base + 4 * (depth.min(depth - closing).max(0)) as usize));
            out.push_str(line);
        }
        out.push('\n');
        // However many brackets a line opens, it adds one level.
        depth = (depth + balance(line).clamp(-99, 1)).max(0);
    }
}

fn width(line: &str) -> usize {
    line.chars().take_while(|c| c.is_whitespace()).map(|c| if c == '\t' { 2 } else { 1 }).sum()
}

/// In an app the indentation is the structure, so nesting is kept exactly and
/// only its width is normalised, to two spaces a level.
fn format_app(source: &str) -> String {
    let mut out = String::new();
    let mut levels: Vec<usize> = Vec::new();
    let lines: Vec<&str> = source.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let text = line.trim();
        if text.is_empty() {
            out.push('\n');
            i += 1;
            continue;
        }
        let end = chunk_end(&lines, i);
        if starts_core(line) {
            block(&lines[i..=end], 0, &mut out);
        } else if text.starts_with("//") {
            // A comment belongs to the line after it.
            let next = lines[i..].iter().find(|l| !l.trim().is_empty() && !l.trim().starts_with("//"));
            let own = next.map_or(0, |l| if starts_core(l) { 0 } else { width(l) });
            out.push_str(&"  ".repeat(levels.iter().filter(|l| **l < own).count()));
            out.push_str(text);
            out.push('\n');
        } else {
            let own = width(line);
            while levels.last().is_some_and(|l| *l >= own) {
                levels.pop();
            }
            block(&lines[i..=end], 2 * levels.len(), &mut out);
            levels.push(own);
        }
        i = end + 1;
    }
    out
}
