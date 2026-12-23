// Just enough JSON for the language server and the development servers:
// read it, change it, write it back. Numbers are kept exactly as written.

pub fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 32 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[derive(Clone)]
pub enum Json {
    Null,
    Bool(bool),
    /// Kept as written, so an id is sent back exactly as it came.
    Number(String),
    Text(String),
    List(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    pub fn parse(s: &str) -> Option<Json> {
        let chars: Vec<char> = s.chars().collect();
        let mut at = 0;
        let value = Json::value(&chars, &mut at, 0)?;
        Json::space(&chars, &mut at);
        (at == chars.len()).then_some(value)
    }

    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Object(fields) => fields.iter().find(|f| f.0 == key).map(|f| &f.1),
            _ => None,
        }
    }

    /// Set a field of an object, keeping the order fields were first given in.
    pub fn set(&mut self, key: &str, value: Json) {
        if let Json::Object(fields) = self {
            match fields.iter_mut().find(|f| f.0 == key) {
                Some(f) => f.1 = value,
                None => fields.push((key.to_string(), value)),
            }
        }
    }

    pub fn whole(&self) -> Option<i64> {
        match self {
            Json::Number(n) => n.parse().ok(),
            _ => None,
        }
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            Json::Text(s) => Some(s),
            _ => None,
        }
    }

    pub fn write(&self) -> String {
        match self {
            Json::Null => "null".into(),
            Json::Bool(b) => b.to_string(),
            Json::Number(n) => n.clone(),
            Json::Text(s) => quote(s),
            Json::List(all) => format!("[{}]", all.iter().map(Json::write).collect::<Vec<_>>().join(",")),
            Json::Object(fields) => {
                let parts: Vec<String> = fields.iter().map(|(k, v)| format!("{}:{}", quote(k), v.write())).collect();
                format!("{{{}}}", parts.join(","))
            }
        }
    }

    fn space(c: &[char], at: &mut usize) {
        while c.get(*at).is_some_and(|ch| ch.is_whitespace()) {
            *at += 1;
        }
    }

    fn word(c: &[char], at: &mut usize, word: &str, value: Json) -> Option<Json> {
        let end = *at + word.len();
        (c.get(*at..end)?.iter().copied().eq(word.chars())).then(|| {
            *at = end;
            value
        })
    }

    fn value(c: &[char], at: &mut usize, depth: usize) -> Option<Json> {
        if depth > 100 {
            return None;
        }
        Json::space(c, at);
        match *c.get(*at)? {
            'n' => Json::word(c, at, "null", Json::Null),
            't' => Json::word(c, at, "true", Json::Bool(true)),
            'f' => Json::word(c, at, "false", Json::Bool(false)),
            '"' => Json::string(c, at).map(Json::Text),
            '[' => {
                *at += 1;
                let mut all = Vec::new();
                loop {
                    Json::space(c, at);
                    if *c.get(*at)? == ']' {
                        *at += 1;
                        return Some(Json::List(all));
                    }
                    if !all.is_empty() {
                        (*c.get(*at)? == ',').then_some(())?;
                        *at += 1;
                    }
                    all.push(Json::value(c, at, depth + 1)?);
                }
            }
            '{' => {
                *at += 1;
                let mut fields = Vec::new();
                loop {
                    Json::space(c, at);
                    if *c.get(*at)? == '}' {
                        *at += 1;
                        return Some(Json::Object(fields));
                    }
                    if !fields.is_empty() {
                        (*c.get(*at)? == ',').then_some(())?;
                        *at += 1;
                        Json::space(c, at);
                    }
                    let key = Json::string(c, at)?;
                    Json::space(c, at);
                    (*c.get(*at)? == ':').then_some(())?;
                    *at += 1;
                    fields.push((key, Json::value(c, at, depth + 1)?));
                }
            }
            _ => {
                let start = *at;
                while c.get(*at).is_some_and(|ch| ch.is_ascii_digit() || "+-.eE".contains(*ch)) {
                    *at += 1;
                }
                let n: String = c[start..*at].iter().collect();
                n.parse::<f64>().ok().map(|_| Json::Number(n))
            }
        }
    }

    fn string(c: &[char], at: &mut usize) -> Option<String> {
        (*c.get(*at)? == '"').then_some(())?;
        *at += 1;
        let mut out = String::new();
        let hex = |c: &[char], at: &mut usize| -> Option<u32> {
            let digits: String = c.get(*at..*at + 4)?.iter().collect();
            *at += 4;
            u32::from_str_radix(&digits, 16).ok()
        };
        loop {
            let ch = *c.get(*at)?;
            *at += 1;
            match ch {
                '"' => return Some(out),
                '\\' => {
                    let e = *c.get(*at)?;
                    *at += 1;
                    match e {
                        'n' => out.push('\n'),
                        't' => out.push('\t'),
                        'r' => out.push('\r'),
                        'b' => out.push('\u{8}'),
                        'f' => out.push('\u{c}'),
                        'u' => {
                            let mut code = hex(c, at)?;
                            // Characters outside the basic plane arrive as two halves.
                            if (0xD800..0xDC00).contains(&code) && c.get(*at) == Some(&'\\') && c.get(*at + 1) == Some(&'u') {
                                *at += 2;
                                let low = hex(c, at)?;
                                code = 0x10000 + ((code - 0xD800) << 10) + (low.wrapping_sub(0xDC00) & 0x3FF);
                            }
                            out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                        }
                        other => out.push(other),
                    }
                }
                other => out.push(other),
            }
        }
    }
}
