// What an installable app needs beside its page: a manifest that describes it
// to the device, icons, and a worker that keeps a copy for when there is no
// connection. The icons are drawn here, from the same line drawings the app
// uses, so there is nothing to design and no image library to depend on.

use super::icons::drawing;
use super::{color, slug, App};
use crate::json::quote;

const WORKER: &str = include_str!("worker.js");

/// Letters and digits as lines on the same 24 by 24 grid as the icons.
const LETTERS: &[(char, &str)] = &[
    ('A', "M5 19.5L12 4.5l7 15M7.6 14h8.8"),
    ('B', "M7 4.5v15M7 4.5h5.5a3.6 3.6 0 0 1 0 7.2H7M7 11.7h6.3a3.9 3.9 0 0 1 0 7.8H7"),
    ('C', "M18.3 7.6A7.6 7.6 0 1 0 18.3 16.4"),
    ('D', "M7 4.5v15M7 4.5h3.5a7.5 7.5 0 0 1 0 15H7"),
    ('E', "M17 4.5H7.5v15H17M7.5 12h8"),
    ('F', "M17 4.5H7.5v15M7.5 12h8"),
    ('G', "M18.3 7.4A7.6 7.6 0 1 0 19.4 12.6h-6"),
    ('H', "M6 4.5v15M18 4.5v15M6 12h12"),
    ('I', "M12 4.5v15"),
    ('J', "M15.5 4.5v10a4.5 4.5 0 0 1-9 0"),
    ('K', "M7 4.5v15M17.5 4.5L7 13.5M10.8 10.4L18 19.5"),
    ('L', "M8 4.5v15h9"),
    ('M', "M4.5 19.5v-15L12 14l7.5-9.5v15"),
    ('N', "M6 19.5v-15l12 15v-15"),
    ('O', "M4.4 12a7.6 7.6 0 1 0 15.2 0a7.6 7.6 0 1 0-15.2 0"),
    ('P', "M7 19.5v-15h5.8a4.4 4.4 0 0 1 0 8.8H7"),
    ('Q', "M4.4 12a7.6 7.6 0 1 0 15.2 0a7.6 7.6 0 1 0-15.2 0M14 14.5l5 5"),
    ('R', "M7 19.5v-15h5.8a4.3 4.3 0 0 1 0 8.6H7M12.5 13.1l5 6.4"),
    ('S', "M16.8 7.3C16 5.5 14.2 4.5 12 4.5c-2.7 0-4.7 1.5-4.7 3.7C7.3 13 17 10.5 17 15.6c0 2.4-2.2 3.9-5 3.9-2.5 0-4.5-1.2-5.2-3.2"),
    ('T', "M5.5 4.5h13M12 4.5v15"),
    ('U', "M6 4.5v9a6 6 0 0 0 12 0v-9"),
    ('V', "M5 4.5l7 15 7-15"),
    ('W', "M3.5 4.5l4.2 15L12 7.5l4.3 12 4.2-15"),
    ('X', "M6 4.5l12 15M18 4.5l-12 15"),
    ('Y', "M5.5 4.5L12 12.5l6.5-8M12 12.5v7"),
    ('Z', "M6 4.5h12l-12 15h12"),
    ('0', "M12 4.5a5.5 7.5 0 1 0 0 15a5.5 7.5 0 1 0 0-15"),
    ('1', "M8.5 7.5l4-3v15"),
    ('2', "M7.2 8.5a4.8 4.3 0 1 1 8.3 3.6L7 19.5h10.2"),
    ('3', "M7.5 4.5h9l-5 6a4.6 4.6 0 1 1-4.7 6.5"),
    ('4', "M14.5 19.5v-15l-8.5 10.5h12"),
    ('5', "M16.5 4.5H8.7l-.9 6.9a4.7 4.7 0 1 1-.6 6.3"),
    ('6', "M15.5 4.5c-4.5 1.5-8 5.5-8 10a4.7 4.7 0 1 0 1.6-3.6"),
    ('7', "M6.5 4.5h11l-6.5 15"),
    ('8', "M12 4.5a3.6 3.6 0 1 0 0 7.2a3.9 3.9 0 1 1 0 7.8a3.9 3.9 0 1 1 0-7.8a3.6 3.6 0 1 0 0-7.2"),
    ('9', "M8.5 19.5c4.5-1.5 8-5.5 8-10a4.7 4.7 0 1 0-1.6 3.6"),
];

/// The drawing on the app's icon: the one it chose, or its first letter.
pub fn mark(app: &App) -> String {
    if let Some(icon) = app.icon {
        return drawing(icon).to_string();
    }
    let first = app.name.chars().find(|c| c.is_alphanumeric()).unwrap_or(' ').to_ascii_uppercase();
    match LETTERS.iter().find(|l| l.0 == first) {
        Some(l) => format!("<path d=\"{}\"/>", l.1),
        None => drawing("star").to_string(),
    }
}

/// The icon as a picture the browser can show in its tab.
pub fn favicon(app: &App) -> String {
    let (from, to, on) = colors(app);
    let svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 40 40'><linearGradient id='g' x2='0' y2='1'><stop stop-color='{from}'/><stop offset='1' stop-color='{to}'/></linearGradient><rect width='40' height='40' rx='10' fill='url(%23g)'/><g transform='translate(8 8)' fill='none' stroke='{on}' stroke-width='2.4' stroke-linecap='round' stroke-linejoin='round'>{}</g></svg>",
        mark(app).replace('"', "'")
    );
    format!("data:image/svg+xml,{}", svg.replace('#', "%23").replace("%2523", "%23").replace('<', "%3C").replace('>', "%3E"))
}

fn colors(app: &App) -> (String, String, String) {
    let hex = |i: usize, other: (u8, u8, u8)| color::hex(color::parse(&app.theme.colors[i]).unwrap_or(other));
    (hex(5, (240, 201, 117)), hex(4, (217, 169, 75)), hex(6, (11, 11, 16)))
}

/// The name under the icon. Phones cut it off after about a dozen letters.
pub fn short(name: &str) -> String {
    let first = name.split_whitespace().next().unwrap_or(name);
    if name.chars().count() <= 12 { name.into() } else { first.into() }
}

pub fn files(app: &App, html: &str) -> Vec<(String, Vec<u8>)> {
    let lines = lines(&mark(app));
    let about = app.about.clone().unwrap_or_else(|| app.name.clone());
    let shortcuts: Vec<String> = app
        .pages
        .iter()
        .skip(1)
        .filter(|p| p.listed)
        .take(4)
        .map(|p| format!("{{\"name\":{},\"url\":{}}}", quote(&p.name), quote(&format!("./#{}", p.route))))
        .collect();
    let manifest = format!(
        "{{\"name\":{},\"short_name\":{},\"description\":{},\"start_url\":\"./\",\"scope\":\"./\",\"display\":\"standalone\",\"background_color\":{bg},\"theme_color\":{bg},\"icons\":[{{\"src\":\"icon-192.png\",\"sizes\":\"192x192\",\"type\":\"image/png\"}},{{\"src\":\"icon-512.png\",\"sizes\":\"512x512\",\"type\":\"image/png\"}},{{\"src\":\"icon-full.png\",\"sizes\":\"512x512\",\"type\":\"image/png\",\"purpose\":\"maskable\"}}],\"shortcuts\":[{}]}}\n",
        quote(&app.name),
        quote(&short(&app.name)),
        quote(&about),
        shortcuts.join(","),
        bg = quote(&app.theme.colors[0]),
    );
    let mut out = vec![
        ("app.webmanifest".to_string(), manifest.into_bytes()),
        ("icon-192.png".to_string(), picture(app, &lines, 192, true)),
        ("icon-512.png".to_string(), picture(app, &lines, 512, true)),
        ("icon-full.png".to_string(), picture(app, &lines, 512, false)),
        ("icon-apple.png".to_string(), picture(app, &lines, 180, false)),
    ];
    // The worker carries the version, so a new build replaces the kept copy.
    let mut version = fnv(html.as_bytes(), 0xcbf2_9ce4_8422_2325);
    for (_, data) in &out {
        version = fnv(data, version);
    }
    // No slug holds a colon, so one app never touches what another kept.
    let worker = WORKER.replace("/*NAME*/", &format!("bold:{}:", slug(&app.name))).replace("/*VERSION*/", &format!("{version:016x}"));
    out.push(("worker.js".to_string(), worker.into_bytes()));
    out
}

fn fnv(data: &[u8], start: u64) -> u64 {
    data.iter().fold(start, |h, b| (h ^ *b as u64).wrapping_mul(0x100_0000_01b3))
}

type Point = (f64, f64);

/// The lines of a drawing, as short straight pieces.
fn lines(svg: &str) -> Vec<(Point, Point)> {
    let mut out = Vec::new();
    for shape in svg.split('<').skip(1) {
        let get = |name: &str| -> Option<&str> {
            let at = shape.find(&format!(" {name}=\""))? + name.len() + 3;
            shape[at..].split('"').next()
        };
        let num = |name: &str| get(name).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
        if shape.starts_with("path") {
            path(get("d").unwrap_or(""), &mut out);
        } else if shape.starts_with("circle") {
            let (x, y, r) = (num("cx"), num("cy"), num("r"));
            path(&format!("M{} {y}a{r} {r} 0 1 0 {} 0a{r} {r} 0 1 0 {} 0", x - r, r * 2.0, -r * 2.0), &mut out);
        } else if shape.starts_with("rect") {
            let (x, y, w, h, r) = (num("x"), num("y"), num("width"), num("height"), num("rx"));
            let (a, b) = (w - r * 2.0, h - r * 2.0);
            path(
                &format!("M{} {y}h{a}a{r} {r} 0 0 1 {r} {r}v{b}a{r} {r} 0 0 1 {} {r}h{}a{r} {r} 0 0 1 {} {}v{}a{r} {r} 0 0 1 {r} {}", x + r, -r, -a, -r, -r, -b, -r),
                &mut out,
            );
        }
    }
    out
}

/// The part of SVG paths that the drawings use: M L H V C S A Z, both cases.
fn path(d: &str, out: &mut Vec<(Point, Point)>) {
    let b = d.as_bytes();
    let mut i = 0;
    // An arc's two flags may stand against each other and the next number.
    let number = |i: &mut usize, flag: bool| -> Option<f64> {
        while *i < b.len() && (b[*i] == b' ' || b[*i] == b',') {
            *i += 1;
        }
        let start = *i;
        if flag {
            *i += 1;
        } else {
            let mut dot = false;
            while *i < b.len() && (b[*i].is_ascii_digit() || b[*i] == b'.' && !dot || b[*i] == b'-' && *i == start) {
                dot |= b[*i] == b'.';
                *i += 1;
            }
        }
        d.get(start..*i)?.parse().ok()
    };
    let (mut at, mut first, mut kind) = ((0.0, 0.0), (0.0, 0.0), b'M');
    // The end of the last curve's handle, which S carries on from.
    let mut handle: Option<Point> = None;
    loop {
        while i < b.len() && (b[i] == b' ' || b[i] == b',') {
            i += 1;
        }
        if i >= b.len() {
            return;
        }
        if b[i].is_ascii_alphabetic() {
            kind = b[i];
            i += 1;
        }
        let smooth = handle.take();
        let (dx, dy) = if kind.is_ascii_lowercase() { at } else { (0.0, 0.0) };
        let mut to = |p: Point, at: &mut Point| {
            out.push((*at, p));
            *at = p;
        };
        let mut n = |flag| number(&mut i, flag);
        match kind.to_ascii_uppercase() {
            b'M' => {
                let (Some(x), Some(y)) = (n(false), n(false)) else { return };
                at = (x + dx, y + dy);
                first = at;
                // More pairs after a move are lines.
                kind = if kind == b'M' { b'L' } else { b'l' };
            }
            b'L' => {
                let (Some(x), Some(y)) = (n(false), n(false)) else { return };
                to((x + dx, y + dy), &mut at);
            }
            b'H' => {
                let Some(x) = n(false) else { return };
                to((x + dx, at.1), &mut at);
            }
            b'V' => {
                let Some(y) = n(false) else { return };
                to((at.0, y + dy), &mut at);
            }
            b'C' | b'S' => {
                let mut p = [0.0; 6];
                let short = kind.eq_ignore_ascii_case(&b'S');
                if short {
                    let back = smooth.unwrap_or(at);
                    (p[0], p[1]) = (2.0 * at.0 - back.0 - dx, 2.0 * at.1 - back.1 - dy);
                }
                for v in &mut p[if short { 2 } else { 0 }..] {
                    let Some(x) = n(false) else { return };
                    *v = x;
                }
                let (s, q, r, e) = (at, (p[0] + dx, p[1] + dy), (p[2] + dx, p[3] + dy), (p[4] + dx, p[5] + dy));
                handle = Some(r);
                for k in 1..=24 {
                    let t = k as f64 / 24.0;
                    let u = 1.0 - t;
                    let mix = |a: f64, b: f64, c: f64, d: f64| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
                    to((mix(s.0, q.0, r.0, e.0), mix(s.1, q.1, r.1, e.1)), &mut at);
                }
            }
            b'A' => {
                let (Some(rx), Some(ry), Some(_), Some(large), Some(sweep), Some(x), Some(y)) =
                    (n(false), n(false), n(false), n(true), n(true), n(false), n(false))
                else {
                    return;
                };
                arc(at, (x + dx, y + dy), rx, ry, large != 0.0, sweep != 0.0, &mut |p| to(p, &mut at));
            }
            b'Z' => to(first, &mut at),
            _ => return,
        }
    }
}

/// An arc between two points, by the rules in the SVG standard. No drawing
/// here turns its ellipse.
fn arc(from: Point, end: Point, rx: f64, ry: f64, large: bool, sweep: bool, to: &mut dyn FnMut(Point)) {
    let (hx, hy) = ((from.0 - end.0) / 2.0, (from.1 - end.1) / 2.0);
    if rx <= 0.0 || ry <= 0.0 || hx == 0.0 && hy == 0.0 {
        to(end);
        return;
    }
    let grow = ((hx / rx).powi(2) + (hy / ry).powi(2)).sqrt().max(1.0);
    let (rx, ry) = (rx * grow, ry * grow);
    let (a, b) = ((hx / rx).powi(2), (hy / ry).powi(2));
    let mut k = ((1.0 - a - b) / (a + b)).max(0.0).sqrt();
    if large == sweep {
        k = -k;
    }
    let (ox, oy) = (k * rx * hy / ry, -k * ry * hx / rx);
    let (cx, cy) = (ox + (from.0 + end.0) / 2.0, oy + (from.1 + end.1) / 2.0);
    let start = ((hy - oy) / ry).atan2((hx - ox) / rx);
    let mut turn = ((-hy - oy) / ry).atan2((-hx - ox) / rx) - start;
    let whole = std::f64::consts::TAU;
    if sweep && turn < 0.0 {
        turn += whole;
    } else if !sweep && turn > 0.0 {
        turn -= whole;
    }
    let steps = (turn.abs() * 8.0).ceil().max(2.0) as usize;
    for i in 1..=steps {
        let t = start + turn * i as f64 / steps as f64;
        to(if i == steps { end } else { (cx + rx * t.cos(), cy + ry * t.sin()) });
    }
}

/// The app's icon as a PNG. A rounded one stands by itself; a square one is
/// for devices that cut icons to their own shape.
fn picture(app: &App, lines: &[(Point, Point)], size: usize, rounded: bool) -> Vec<u8> {
    let (from, to, on) = colors(app);
    let rgb = |s: &str| color::parse(s).expect("written by color::hex");
    let (from, to, on) = (rgb(&from), rgb(&to), rgb(&on));
    let side = size as f64;
    // What is drawn stays inside the middle that every shape leaves whole.
    let scale = side * if rounded { 0.62 } else { 0.5 } / 24.0;
    let shift = (side - 24.0 * scale) / 2.0;
    let half = 1.25 * scale;
    // How far every pixel is from the nearest line, only close to the lines.
    let mut far = vec![f64::MAX; size * size];
    for (a, b) in lines {
        let place = |p: &Point| (p.0 * scale + shift, p.1 * scale + shift);
        let ((ax, ay), (bx, by)) = (place(a), place(b));
        let reach = half + 1.5;
        let span = |p: f64, q: f64| ((p.min(q) - reach).max(0.0) as usize, ((p.max(q) + reach).max(0.0) as usize).min(size - 1));
        let ((x0, x1), (y0, y1)) = (span(ax, bx), span(ay, by));
        let (dx, dy) = (bx - ax, by - ay);
        let long = dx * dx + dy * dy;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f64 + 0.5 - ax, y as f64 + 0.5 - ay);
                let t = if long > 0.0 { ((px * dx + py * dy) / long).clamp(0.0, 1.0) } else { 0.0 };
                let d = (px - t * dx).hypot(py - t * dy);
                let had = &mut far[y * size + x];
                *had = had.min(d);
            }
        }
    }
    let corner = side * 0.225;
    let mut data = Vec::with_capacity((size * 4 + 1) * size);
    for y in 0..size {
        data.push(0);
        let t = (y as f64 + 0.5) / side;
        for x in 0..size {
            let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
            let ink = (half - far[y * size + x] + 0.5).clamp(0.0, 1.0);
            let mut alpha = 1.0;
            if rounded {
                let out = |p: f64| (corner - p.min(side - p)).max(0.0);
                alpha = (corner - out(px).hypot(out(py)) + 0.5).clamp(0.0, 1.0);
            }
            for (f, e, o) in [(from.0, to.0, on.0), (from.1, to.1, on.1), (from.2, to.2, on.2)] {
                let back = f as f64 + (e as f64 - f as f64) * t;
                data.push((back + (o as f64 - back) * ink).round() as u8);
            }
            data.push((alpha * 255.0).round() as u8);
        }
    }
    png(size, data)
}

fn png(size: usize, mut data: Vec<u8>) -> Vec<u8> {
    // Each byte becomes the difference from the pixel before it, which turns
    // a background that is even along each row into long runs of nothing.
    for row in data.chunks_mut(size * 4 + 1) {
        row[0] = 1;
        for x in (5..row.len()).rev() {
            row[x] = row[x].wrapping_sub(row[x - 4]);
        }
    }
    let table: Vec<u32> = (0..256u32).map(|n| (0..8).fold(n, |c, _| if c & 1 == 1 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 })).collect();
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8; 4], body: &[u8]| {
        out.extend((body.len() as u32).to_be_bytes());
        let mut all = kind.to_vec();
        all.extend(body);
        let sum = !all.iter().fold(!0u32, |c, b| table[((c ^ *b as u32) & 255) as usize] ^ (c >> 8));
        out.extend(all);
        out.extend(sum.to_be_bytes());
    };
    let side = (size as u32).to_be_bytes();
    let mut head = [side, side].concat();
    head.extend([8, 6, 0, 0, 0]);
    chunk(b"IHDR", &head);
    chunk(b"IDAT", &squeeze(&data));
    chunk(b"IEND", &[]);
    out
}

/// Deflate with the fixed codes, looking for repeats one byte, one pixel and
/// one row back. That is all these pictures need.
fn squeeze(data: &[u8]) -> Vec<u8> {
    let (mut out, mut hold, mut held) = (vec![0x78, 0x01], 0u32, 0u32);
    let mut put = |out: &mut Vec<u8>, bits: u32, n: u32| {
        hold |= bits << held;
        held += n;
        while held >= 8 {
            out.push(hold as u8);
            hold >>= 8;
            held -= 8;
        }
    };
    let turned = |code: u32, n: u32| code.reverse_bits() >> (32 - n);
    let symbol = |v: u32| match v {
        0..=143 => (turned(48 + v, 8), 8),
        144..=255 => (turned(400 + v - 144, 9), 9),
        256..=279 => (turned(v - 256, 7), 7),
        _ => (turned(192 + v - 280, 8), 8),
    };
    put(&mut out, 3, 3);
    let mut i = 0;
    while i < data.len() {
        let same = |back: usize| if back > i { 0 } else { data[i..].iter().zip(&data[i - back..]).take(258).take_while(|(a, b)| a == b).count() };
        let (near, pixel) = (same(1), same(4));
        // Distance 1 is code 0 and distance 4 is code 3, neither with extra bits.
        let (length, distance) = if near >= pixel { (near, 0) } else { (pixel, 3) };
        if length < 4 {
            let (code, n) = symbol(data[i] as u32);
            put(&mut out, code, n);
            i += 1;
            continue;
        }
        let (mut code, mut base, mut extra) = (257, 3, 0);
        if length == 258 {
            (code, base) = (285, 258);
        } else {
            while length >= base + (1 << extra) {
                base += 1 << extra;
                code += 1;
                extra = if code < 265 { 0 } else { (code - 261) / 4 };
            }
        }
        let (bits, n) = symbol(code);
        put(&mut out, bits, n);
        put(&mut out, (length - base) as u32, extra);
        put(&mut out, turned(distance, 5), 5);
        i += length;
    }
    let (bits, n) = symbol(256);
    put(&mut out, bits, n);
    put(&mut out, 0, 7);
    let (mut a, mut b) = (1u32, 0u32);
    for x in data {
        a = (a + *x as u32) % 65521;
        b = (b + a) % 65521;
    }
    out.extend((b << 16 | a).to_be_bytes());
    out
}
