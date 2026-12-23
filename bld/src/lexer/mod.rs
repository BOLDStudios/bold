// BOLD lexer: turns .bold source text into a token stream.
// Phase 1 of the bld compiler pipeline.

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    // keywords
    Fn,
    Let,
    Mut,
    Struct,
    Import,
    If,
    Else,
    For,
    In,
    While,
    Return,
    True,
    False,
    // literals and identifiers
    Ident(String),
    Int(i64),
    Float(f64),
    Str(String),
    /// A string with `{expression}` holes in it.
    Template(Vec<Part>),
    // punctuation
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Comma,
    Colon,
    Dot,
    DotDot,
    /// `=>`, between the name of an item and the rule for it.
    FatArrow,
    Arrow,
    // operators
    Assign,
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    AndAnd,
    OrOr,
    Bang,
    Eof,
}

/// One piece of an interpolated string.
#[derive(Debug, Clone, PartialEq)]
pub enum Part {
    Text(String),
    Code(Vec<Token>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub tok: Tok,
    pub line: usize,
    /// True when this is the first token on its line. The parser uses it so a
    /// statement never swallows the line below it.
    pub first: bool,
}

pub fn lex(src: &str) -> Result<Vec<Token>, (usize, String)> {
    lex_at(src, 1)
}

/// Lex a fragment that starts at `first_line` of a larger file.
pub fn lex_at(src: &str, first_line: usize) -> Result<Vec<Token>, (usize, String)> {
    let chars: Vec<char> = src.chars().collect();
    let mut toks: Vec<Token> = Vec::new();
    let mut i = 0usize;
    let mut line = first_line;
    let mut last_line = 0usize;

    macro_rules! push {
        ($t:expr) => {{
            toks.push(Token { tok: $t, line, first: line != last_line });
            last_line = line;
        }};
    }

    while i < chars.len() {
        let c = chars[i];

        // whitespace
        if c == '\n' {
            line += 1;
            i += 1;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            continue;
        }

        // comments
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }

        // strings
        if c == '"' {
            let start_line = line;
            let mut s = String::new();
            let mut parts: Vec<Part> = Vec::new();
            i += 1;
            loop {
                // A missing quote is found on its own line, not wherever the next
                // quote happens to be.
                if i >= chars.len() || chars[i] == '\n' {
                    return Err((start_line, "this text never closes. Add the missing \", or write \\n for a new line".into()));
                }
                let ch = chars[i];
                if ch == '"' {
                    i += 1;
                    break;
                }
                if ch == '\\' && i + 1 < chars.len() {
                    i += 1;
                    match chars[i] {
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        '"' => s.push('"'),
                        '\\' => s.push('\\'),
                        '{' => s.push('{'),
                        '}' => s.push('}'),
                        other => {
                            return Err((line, format!("unknown escape sequence \\{}", other)))
                        }
                    }
                    i += 1;
                    continue;
                }
                // `{name}` or `{a + b}` is a hole. A brace followed by anything
                // that cannot start an expression stays ordinary text.
                if ch == '{' && i + 1 < chars.len() && starts_hole(chars[i + 1]) {
                    let end = hole_end(&chars, i + 1).ok_or((
                        line,
                        "this { opens a value inside the text but never closes. Add }, or write \\{ for a plain brace".to_string(),
                    ))?;
                    let code: String = chars[i + 1..end].iter().collect();
                    if code.contains('\n') {
                        return Err((line, "this { opens a value inside the text but does not close on its line".into()));
                    }
                    if !s.is_empty() {
                        parts.push(Part::Text(std::mem::take(&mut s)));
                    }
                    parts.push(Part::Code(lex_at(&code, line)?));
                    i = end + 1;
                    continue;
                }
                s.push(ch);
                i += 1;
            }
            if parts.is_empty() {
                push!(Tok::Str(s));
            } else {
                if !s.is_empty() {
                    parts.push(Part::Text(s));
                }
                push!(Tok::Template(parts));
            }
            continue;
        }

        // numbers
        if c.is_ascii_digit() {
            let mut num = String::new();
            while i < chars.len() && chars[i].is_ascii_digit() {
                num.push(chars[i]);
                i += 1;
            }
            // a '.' is part of the number only if followed by a digit (not '..')
            if i + 1 < chars.len() && chars[i] == '.' && chars[i + 1].is_ascii_digit() {
                num.push('.');
                i += 1;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    num.push(chars[i]);
                    i += 1;
                }
                let v: f64 = num
                    .parse()
                    .map_err(|_| (line, format!("invalid float literal {}", num)))?;
                push!(Tok::Float(v));
            } else {
                let v: i64 = num
                    .parse()
                    .map_err(|_| (line, format!("invalid integer literal {}", num)))?;
                push!(Tok::Int(v));
            }
            if i < chars.len() && (chars[i].is_alphabetic() || chars[i] == '_') {
                return Err((line, format!("a number cannot run into a letter: {}{}", num, chars[i])));
            }
            continue;
        }

        // identifiers and keywords
        if c.is_alphabetic() || c == '_' {
            let mut id = String::new();
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                id.push(chars[i]);
                i += 1;
            }
            let tok = match id.as_str() {
                "fn" => Tok::Fn,
                "let" => Tok::Let,
                "mut" => Tok::Mut,
                "struct" => Tok::Struct,
                "import" => Tok::Import,
                "if" => Tok::If,
                "else" => Tok::Else,
                "for" => Tok::For,
                "in" => Tok::In,
                "while" => Tok::While,
                "return" => Tok::Return,
                "true" => Tok::True,
                "false" => Tok::False,
                _ => Tok::Ident(id),
            };
            push!(tok);
            continue;
        }

        // operators and punctuation
        let two: String = chars[i..chars.len().min(i + 2)].iter().collect();
        let matched2 = match two.as_str() {
            "->" => Some(Tok::Arrow),
            ".." => Some(Tok::DotDot),
            "=>" => Some(Tok::FatArrow),
            "==" => Some(Tok::Eq),
            "!=" => Some(Tok::Ne),
            "<=" => Some(Tok::Le),
            ">=" => Some(Tok::Ge),
            "&&" => Some(Tok::AndAnd),
            "||" => Some(Tok::OrOr),
            _ => None,
        };
        if let Some(t) = matched2 {
            push!(t);
            i += 2;
            continue;
        }

        let matched1 = match c {
            '(' => Some(Tok::LParen),
            ')' => Some(Tok::RParen),
            '[' => Some(Tok::LBracket),
            ']' => Some(Tok::RBracket),
            '{' => Some(Tok::LBrace),
            '}' => Some(Tok::RBrace),
            ',' => Some(Tok::Comma),
            ':' => Some(Tok::Colon),
            '.' => Some(Tok::Dot),
            '=' => Some(Tok::Assign),
            '<' => Some(Tok::Lt),
            '>' => Some(Tok::Gt),
            '+' => Some(Tok::Plus),
            '-' => Some(Tok::Minus),
            '*' => Some(Tok::Star),
            '/' => Some(Tok::Slash),
            '%' => Some(Tok::Percent),
            '!' => Some(Tok::Bang),
            _ => None,
        };
        match matched1 {
            Some(t) => {
                push!(t);
                i += 1;
            }
            None => return Err((line, format!("unexpected character '{}'", c))),
        }
    }

    toks.push(Token {
        tok: Tok::Eof,
        line,
        first: true,
    });
    Ok(toks)
}

fn starts_hole(c: char) -> bool {
    c.is_alphabetic() || c == '_' || c == '('
}

/// Index of the `}` that closes a hole opened just before `i`.
fn hole_end(chars: &[char], mut i: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut in_str = false;
    while i < chars.len() {
        match chars[i] {
            '\n' => return None,
            '\\' if in_str => i += 1,
            '"' => in_str = !in_str,
            '{' if !in_str => depth += 1,
            '}' if !in_str && depth == 0 => return Some(i),
            '}' if !in_str => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    None
}

impl Tok {
    /// How a token reads in an error message.
    pub fn show(&self) -> String {
        let s = match self {
            Tok::Fn => "fn",
            Tok::Let => "let",
            Tok::Mut => "mut",
            Tok::Struct => "struct",
            Tok::Import => "import",
            Tok::If => "if",
            Tok::Else => "else",
            Tok::For => "for",
            Tok::In => "in",
            Tok::While => "while",
            Tok::Return => "return",
            Tok::True => "true",
            Tok::False => "false",
            Tok::Ident(n) => return n.clone(),
            Tok::Int(v) => return v.to_string(),
            Tok::Float(v) => return v.to_string(),
            Tok::Str(s) => return format!("\"{}\"", s),
            Tok::Template(_) => "a text value",
            Tok::LParen => "(",
            Tok::RParen => ")",
            Tok::LBracket => "[",
            Tok::RBracket => "]",
            Tok::LBrace => "{",
            Tok::RBrace => "}",
            Tok::Comma => ",",
            Tok::Colon => ":",
            Tok::Dot => ".",
            Tok::DotDot => "..",
            Tok::FatArrow => "=>",
            Tok::Arrow => "->",
            Tok::Assign => "=",
            Tok::Eq => "==",
            Tok::Ne => "!=",
            Tok::Lt => "<",
            Tok::Gt => ">",
            Tok::Le => "<=",
            Tok::Ge => ">=",
            Tok::Plus => "+",
            Tok::Minus => "-",
            Tok::Star => "*",
            Tok::Slash => "/",
            Tok::Percent => "%",
            Tok::AndAnd => "&&",
            Tok::OrOr => "||",
            Tok::Bang => "!",
            Tok::Eof => "the end",
        };
        s.to_string()
    }
}
