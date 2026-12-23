// A program or app split across files. `import "cards.bold"` puts the contents
// of that file where the line stands. The rest of the compiler sees one source,
// and `place` turns a line of it back into a file and a line in that file.

use std::collections::HashSet;

pub struct Bundle {
    pub text: String,
    /// Every file, the main one first.
    pub files: Vec<String>,
    /// For each line of `text`, which file it is from and its line there.
    lines: Vec<(usize, usize)>,
}

/// What went wrong while gathering the files: file, line, message.
pub type Gap = (usize, usize, String);

/// The file named by a line such as `import "parts/cards.bold"`.
pub fn imported(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("import")?.trim_start().strip_prefix('"')?;
    let (name, after) = rest.split_once('"')?;
    let after = after.trim();
    (after.is_empty() || after.starts_with("//")).then_some(name)
}

/// Gather a file and everything it imports. `read` returns the text of a file.
pub fn gather(main: &str, read: &mut dyn FnMut(&str) -> Result<String, String>) -> Result<Bundle, (Bundle, Vec<Gap>)> {
    let mut b = Bundle { text: String::new(), files: vec![main.to_string()], lines: Vec::new() };
    let mut gaps = Vec::new();
    match read(main) {
        Ok(text) => add(&mut b, 0, &text, &mut HashSet::from([main.to_string()]), read, &mut gaps, 0),
        Err(e) => gaps.push((0, 1, e)),
    }
    if gaps.is_empty() { Ok(b) } else { Err((b, gaps)) }
}

fn add(b: &mut Bundle, file: usize, text: &str, seen: &mut HashSet<String>, read: &mut dyn FnMut(&str) -> Result<String, String>, gaps: &mut Vec<Gap>, depth: usize) {
    // Files are joined into one source, where an indented line belongs to what
    // is above it. That must never be a line of another file.
    let mut above = (file > 0).then_some("a file");
    // How many braces are open: an import inside an action would be lost.
    let mut open = 0;
    for (i, line) in text.lines().enumerate() {
        let Some(name) = imported(line) else {
            let what = line.trim_start();
            if !what.is_empty() && !what.starts_with("//") {
                if let Some(above) = above.take().filter(|_| what.len() < line.len()) {
                    let why = if above == "a file" { "the first line of a file starts at the left edge" } else { "nothing goes under an import. Start this line at the left edge" };
                    gaps.push((file, i + 1, why.into()));
                }
            }
            if file > 0 && (line.starts_with("app ") || line.starts_with("app\"")) {
                gaps.push((file, i + 1, "this file is imported into an app, so it cannot start an app of its own".into()));
            }
            open += crate::app::balance(line);
            b.text.push_str(line);
            b.text.push('\n');
            b.lines.push((file, i + 1));
            continue;
        };
        above = Some("an import");
        if open > 0 {
            gaps.push((file, i + 1, "an import goes outside the braces above it. Is a } missing?".into()));
        }
        // The import line itself becomes an empty line, so it keeps its place.
        b.text.push('\n');
        b.lines.push((file, i + 1));
        if !name.ends_with(".bold") || name.starts_with(['/', '\\']) || name.contains(':') {
            gaps.push((file, i + 1, "import takes the path of a .bold file next to this one, such as: import \"cards.bold\"".into()));
            continue;
        }
        let path = join(&b.files[file], name);
        // Two files may both import a third. It is added once.
        if !seen.insert(path.clone()) {
            continue;
        }
        if depth == 40 {
            gaps.push((file, i + 1, "these files import each other too deeply".into()));
            continue;
        }
        match read(&path) {
            Ok(text) => {
                b.files.push(path);
                let id = b.files.len() - 1;
                add(b, id, &text, seen, read, gaps, depth + 1);
            }
            Err(e) => gaps.push((file, i + 1, e)),
        }
    }
}

/// `parts/../cards.bold` beside `apps/social.bold` is `apps/cards.bold`.
fn join(from: &str, name: &str) -> String {
    let from = from.replace('\\', "/");
    let absolute = from.starts_with('/');
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for p in name.split(['/', '\\']) {
        match p {
            "" | "." => {}
            ".." if parts.last().is_some_and(|l| !matches!(*l, "" | "..")) => {
                parts.pop();
            }
            _ => parts.push(p),
        }
    }
    let joined = parts.join("/");
    if absolute && !joined.starts_with('/') { format!("/{joined}") } else { joined }
}

impl Bundle {
    /// The file (by number) and line that a line of the whole came from.
    pub fn place(&self, line: usize) -> (usize, usize) {
        match self.lines.get(line.saturating_sub(1)) {
            Some(p) => *p,
            None => self.lines.last().copied().unwrap_or((0, 1)),
        }
    }

    /// Runs of lines that follow each other in one file: where each starts in
    /// the whole, its file, and its first line there. Used by built apps to
    /// name the right line if something goes wrong while they run.
    pub fn runs(&self) -> Vec<(usize, usize, usize)> {
        let mut out: Vec<(usize, usize, usize)> = Vec::new();
        for (i, (file, line)) in self.lines.iter().enumerate() {
            let next = out.last().is_some_and(|(at, f, l)| f == file && l + (i + 1 - at) == *line);
            if !next {
                out.push((i + 1, *file, *line));
            }
        }
        out
    }
}

/// True when a file is part of an app: it has pages, components or state, but
/// no `app` line of its own.
pub fn is_part(source: &str) -> bool {
    const STARTS: [&str; 17] = [
        "page", "component", "state", "saved", "derive", "load", "data", "theme", "layout", "server", "dialog", "action", "every", "key", "base",
        "collection", "shared",
    ];
    source.lines().filter(|l| !l.starts_with(char::is_whitespace)).any(|l| l.split_whitespace().next().is_some_and(|w| STARTS.contains(&w)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_joined() {
        assert_eq!(join("app.bold", "cards.bold"), "cards.bold");
        assert_eq!(join("apps/app.bold", "../parts/cards.bold"), "parts/cards.bold");
        assert_eq!(join("/a/b/app.bold", "./x/../cards.bold"), "/a/b/cards.bold");
        assert_eq!(join("app.bold", "../cards.bold"), "../cards.bold");
        assert_eq!(join("../app.bold", "../cards.bold"), "../../cards.bold");
        assert_eq!(join("/app.bold", "cards.bold"), "/cards.bold");
    }

    #[test]
    fn files_are_gathered_once_and_lines_keep_their_place() {
        let files = [
            ("app.bold", "app \"A\"\nimport \"a.bold\"\nimport \"b.bold\" // again\nlast"),
            ("a.bold", "one\nimport \"b.bold\"\ntwo"),
            ("b.bold", "import \"a.bold\"\nthree"),
        ];
        let b = gather("app.bold", &mut |p| files.iter().find(|f| f.0 == p).map(|f| f.1.to_string()).ok_or("gone".into())).ok().unwrap();
        assert_eq!(b.text, "app \"A\"\n\none\n\n\nthree\ntwo\n\nlast\n");
        assert_eq!(b.files, ["app.bold", "a.bold", "b.bold"]);
        assert_eq!((b.place(6), b.place(7), b.place(9)), ((2, 2), (1, 3), (0, 4)));
        assert_eq!(b.runs(), [(1, 0, 1), (3, 1, 1), (5, 2, 1), (7, 1, 3), (8, 0, 3)]);
    }

    #[test]
    fn a_missing_file_names_the_import() {
        let gaps = gather("app.bold", &mut |p| if p == "app.bold" { Ok("x\nimport \"a.bold\"\nimport \"/etc/x.bold\"".into()) } else { Err(format!("cannot read {p}")) });
        let gaps = gaps.err().unwrap().1;
        assert_eq!((gaps[0].0, gaps[0].1, gaps[0].2.as_str()), (0, 2, "cannot read a.bold"));
        assert_eq!(gaps[1].1, 3);
    }
}
